# TimePlayer Braille progress track - global plugin for Linda (NVDA for Linux).
# Installed and kept up to date by TimePlayer (timeplayer-core's braille.rs). Do not edit the installed copy.
# The Windows version, for NVDA, is nvda-addon/globalPlugins/timePlayerBraille.py; this one does the same
# with no Windows calls, which Linda does not have.
#
# While TimePlayer is the foreground app and a video is playing or paused, this plugin takes the
# braille display away from Linda (braille.decide_enabled, the same hook NVDA Remote uses) and draws
# the progress track itself:
#   playing -> blank display with a lower g (dots 2-3-5-6) at the current position
#   paused  -> the lower g blinks slowly
# Cursor routing keys are captured before the global commands, so they never reach
# braille.handler.routeTo / doAction on the focused control. They send the cell index and the
# display width to TimePlayer, which seeks silently.
#
# The display is handed back to Linda as soon as TimePlayer stops, loses the foreground, or focus
# lands in an editable text field (so typing in the search box shows normal braille).
#
# IPC with TimePlayer, in $XDG_RUNTIME_DIR/timeplayer (a folder only this user can open):
#   timeplayer_pid.txt           - TimePlayer's process ID, written on startup
#   timeplayer_braille_state.txt - "playing 0.4231", "paused 0.4231", "stopped" or "off", optionally followed by
#                                  where chapters start: "playing 0.4231 0.1200,0.3500,0.8000"
#   timeplayer_braille.sock      - TimePlayer's socket: "touch <cell> <cells>" seeks, "toggle" switches the track

import os
import socket
import tempfile
import time

import api
import braille
import controlTypes
import globalPluginHandler
import gui
import inputCore
import keyboardHandler
from logHandler import log


def _folder():
	base = os.environ.get("XDG_RUNTIME_DIR") or tempfile.gettempdir()
	return os.path.join(base, "timeplayer")


_STATE_FILE = os.path.join(_folder(), "timeplayer_braille_state.txt")
_PID_FILE = os.path.join(_folder(), "timeplayer_pid.txt")
_SOCKET = os.path.join(_folder(), "timeplayer_braille.sock")

# NVDA sorts the parts of identifiers ("kb:control+d+shift"), so normalise ours the same way.
_TOGGLE_GESTURE = inputCore.normalizeGestureIdentifier("kb:control+shift+d")

# Dots 2-3-5-6 (U+2836 - U+2800).
_LOWER_G = 0x36
# Dots 7-8: where a chapter starts, under the line so the lower g stays readable.
_CHAPTER = 0xC0
_POLL_MS = 100
_BLINK_MS = 600


class _WatchedFile:
	"""Re-reads a small text file only when its modification time or size changes."""

	def __init__(self, path):
		self._path = path
		self._stamp = None
		self.text = ""

	def refresh(self):
		try:
			st = os.stat(self._path)
		except OSError:
			self._stamp = None
			self.text = ""
			return
		stamp = (st.st_mtime_ns, st.st_size)
		if stamp == self._stamp:
			return
		try:
			with open(self._path, "r", encoding="utf-8", errors="replace") as f:
				self.text = f.read().strip()
			self._stamp = stamp
		except OSError:
			# TimePlayer is mid-write; try again on the next tick.
			pass


def _processOf(obj):
	try:
		return int(obj.processID or 0)
	except Exception:
		return 0


def _send(message):
	"""Sends a line to TimePlayer's socket; False when TimePlayer isn't listening."""
	try:
		with socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM) as s:
			s.sendto(message.encode("ascii"), _SOCKET)
		return True
	except OSError:
		log.debugWarning("TimePlayer braille: TimePlayer's socket did not take a message", exc_info=True)
		return False


class GlobalPlugin(globalPluginHandler.GlobalPlugin):
	def __init__(self):
		super().__init__()
		self._stateFile = _WatchedFile(_STATE_FILE)
		self._pidFile = _WatchedFile(_PID_FILE)
		self._pid = 0
		# The process of the program in front, from focus and foreground events: asking for it ten times a
		# second would make Linda wait on that program whenever it is busy.
		self._foregroundPid = 0
		self._state = "off"
		self._fraction = 0.0
		self._chapters = []
		self._blinkEpoch = time.monotonic()
		self._owning = False
		self._lastCells = None
		self._lastDisplay = None
		self._needsRedraw = False
		self._focusIsEditable = False
		self._failures = 0
		try:
			self._foregroundPid = _processOf(api.getForegroundObject())
		except Exception:
			self._foregroundPid = 0
		braille.decide_enabled.register(self._decideBrailleEnabled)
		braille.pre_writeCells.register(self._onPreWriteCells)
		self._timer = gui.NonReEntrantTimer(self._tick)
		self._timer.Start(_POLL_MS)
		log.info("TimePlayer braille add-on loaded (Linda)")

	def terminate(self):
		try:
			self._timer.Stop()
		except Exception:
			pass
		self._setOwning(False)
		braille.decide_enabled.unregister(self._decideBrailleEnabled)
		braille.pre_writeCells.unregister(self._onPreWriteCells)
		super().terminate()

	# --- Extension points ---

	def _decideBrailleEnabled(self):
		return not self._owning

	def _onPreWriteCells(self, cells=None, **kwargs):
		# Something else (a cursor blink, a pan key, a driver reconnect) wrote to the display
		# while we own it; put the progress track back on the next tick.
		if self._owning and cells is not None and list(cells) != self._lastCells:
			self._needsRedraw = True

	# --- Events ---

	def event_foreground(self, obj, nextHandler):
		self._foregroundPid = _processOf(obj)
		nextHandler()

	def event_gainFocus(self, obj, nextHandler):
		try:
			states = obj.states
			self._focusIsEditable = controlTypes.State.EDITABLE in states and controlTypes.State.READONLY not in states
		except Exception:
			self._focusIsEditable = False
		pid = _processOf(obj)
		if pid:
			self._foregroundPid = pid
		nextHandler()

	# --- Polling ---

	def _tick(self):
		try:
			self._readIpc()
			self._setOwning(self._shouldOwn())
			if self._owning:
				self._draw()
			self._failures = 0
		except Exception:
			log.debugWarning("TimePlayer braille tick failed", exc_info=True)
			# Never keep hammering Linda with a failing tick: give the display back and stop.
			self._failures += 1
			if self._failures >= 20:
				log.error("TimePlayer braille add-on stopped after repeated errors", exc_info=True)
				self._timer.Stop()
				try:
					self._setOwning(False)
				except Exception:
					pass

	def _readIpc(self):
		self._pidFile.refresh()
		try:
			pid = int(self._pidFile.text or 0)
		except ValueError:
			pid = 0
		# A file left by a TimePlayer that crashed names a process that is gone.
		if pid and not os.path.exists(f"/proc/{pid}"):
			pid = 0
		self._pid = pid

		self._stateFile.refresh()
		parts = self._stateFile.text.split()
		state = parts[0].lower() if parts else "off"
		fraction = self._fraction
		if len(parts) > 1:
			try:
				fraction = min(max(float(parts[1]), 0.0), 1.0)
			except ValueError:
				pass
		chapters = []
		if len(parts) > 2:
			for item in parts[2].split(","):
				try:
					value = float(item)
				except ValueError:
					continue
				if 0.0 < value < 1.0:
					chapters.append(value)
		if state == "paused" and self._state != "paused":
			self._blinkEpoch = time.monotonic()
		self._state = state
		self._fraction = fraction
		self._chapters = chapters

	def _shouldOwn(self):
		if self._state not in ("playing", "paused") or not self._pid:
			return False
		handler = braille.handler
		if handler is None or not handler.displaySize:
			return False
		if not self._isTimePlayerForeground():
			return False
		return not self._focusIsEditable

	def _isTimePlayerForeground(self):
		return bool(self._pid) and self._foregroundPid == self._pid

	def _setOwning(self, owning):
		if owning == self._owning:
			return
		log.debug(f"TimePlayer braille: {'taking' if owning else 'releasing'} the display")
		self._owning = owning
		self._lastCells = None
		handler = braille.handler
		if handler is None:
			return
		# Re-evaluate decide_enabled now; on False braille stops its cursor blink and drops any message.
		handler._refreshEnabled()
		if not owning:
			# Focus and caret changes were ignored while disabled, so rebuild the view of the focus.
			try:
				handler.handleGainFocus(api.getFocusObject())
			except Exception:
				log.debugWarning("TimePlayer braille: could not restore braille", exc_info=True)

	def _draw(self):
		handler = braille.handler
		size = handler.displaySize
		cells = [0] * size
		visible = self._state == "playing" or (
			int((time.monotonic() - self._blinkEpoch) * 1000 / _BLINK_MS) % 2 == 0
		)
		if size:
			for chapter in self._chapters:
				cells[round(chapter * (size - 1))] = _CHAPTER
		if visible and size:
			cells[round(self._fraction * (size - 1))] |= _LOWER_G
		if handler.display is not self._lastDisplay:
			# The driver was reloaded (e.g. Bluetooth reconnect); its cells are unknown.
			self._lastDisplay = handler.display
			self._needsRedraw = True
		if cells == self._lastCells and not self._needsRedraw:
			return
		self._lastCells = cells
		self._needsRedraw = False
		handler._writeCells(cells)

	# --- Cursor routing ---

	def getScript(self, gesture):
		if (
			self._owning
			and isinstance(gesture, braille.BrailleDisplayGesture)
			and gesture.routingIndex is not None
		):
			return self.script_timePlayerSeek
		if (
			isinstance(gesture, keyboardHandler.KeyboardInputGesture)
			and _TOGGLE_GESTURE in gesture.normalizedIdentifiers
			and self._isTimePlayerForeground()
		):
			return self.script_timePlayerToggleBraille
		return super().getScript(gesture)

	def script_timePlayerToggleBraille(self, gesture):
		# Handled here so it works whatever has focus in TimePlayer (including the video).
		# TimePlayer flips the setting, speaks it and rewrites the state file.
		if _send("toggle") and self._owning:
			self._state = "off"
			self._setOwning(False)

	def script_timePlayerSeek(self, gesture):
		size = braille.handler.displaySize
		index = gesture.routingIndex
		if size < 2 or index is None or not 0 <= index < size:
			return
		if not _send(f"touch {index} {size}"):
			return
		# Move the g right away instead of waiting for TimePlayer's next position update.
		self._fraction = index / (size - 1)
		self._blinkEpoch = time.monotonic()
		self._draw()
