TimePlayer
==========

TimePlayer is a YouTube player for Windows, Mac and Linux, with braille display support
through NVDA on Windows. No Google account or sign-in is needed.


Installing
----------

Installer (TimePlayer_setup.exe): run it and follow the steps. It speaks English, Spanish,
Romanian and Ukrainian, and installs for your Windows user only, so it does not ask for
administrator rights. Your settings and library are kept in %LOCALAPPDATA%\TimePlayer.

Portable zip (TimePlayer.zip): extract the whole folder anywhere you can write to (not
Program Files) and run TimePlayer.exe. Because the folder contains portable.txt, your
settings, library and logs are kept inside that folder, so you can carry it on a USB drive.
Delete portable.txt to keep them in %LOCALAPPDATA%\TimePlayer instead.

Mac: TimePlayer-macOS.zip for Apple silicon, TimePlayer-macOS-Intel.zip for Intel Macs, both
macOS 15 or later. Unzip it and move TimePlayer
to Applications; it carries its own mpv, so nothing else needs installing. Video shows
inside TimePlayer's window. The app isn't signed by Apple yet, so macOS warns the first
time you open it; open it from Finder's context menu, Open. The Mac version is new and has
had little testing.

Linux (TimePlayer-x86_64.AppImage): 64-bit Intel or AMD. It needs GTK 3 and WebKitGTK 4.1
from your system. It uses your system's mpv when you have one and its own copy when you
don't. Video shows inside TimePlayer's window through X11 (XWayland on Wayland desktops).
Make the file executable, then run it. Speech goes to Orca, or to Linda (NVDA for Linux) when Linda
is running. The Linux version is
new and has had little testing.

On Mac and Linux, TimePlayer offers its own updates as it does on Windows. On Linux, the
braille add-on is for Linda (NVDA for Linux) and goes into Linda's own add-ons folder; there is
none for the Mac.


First start
-----------

TimePlayer says "Press F1 for help", and focus starts in the search box. Type and press
Enter, or press Control+1 for Featured videos.

If NVDA is installed, TimePlayer asks once whether you use a braille display. Answer Yes to
install a small NVDA add-on that shows the playback position on the display and lets the
routing keys jump through the video; restart NVDA once afterwards. Answer No if you do not
use braille. You can change this later in Settings (F2). The add-on is also included as
TimePlayerBraille.nvda-addon if you prefer to install it from NVDA yourself.


Help
----

TimePlayer keeps quiet while you work, and help is there when you ask for it:

F1 says, in a sentence or two, where you are and the keys that matter most there. Try it
in the search box, a list, the player or Settings.
Control+F1 opens the full help for that place in a window you can read at your own pace.
In lists, the Applications key lists everything you can do with the selected item.


Keys
----

F6 moves between the main areas. / (slash) searches from anywhere.

Video: Control+1 Featured, 2 For You, 3 What's New, 4 Channels, 5 Playlists,
6 Watch Later, 7 History, 8 Queue.
Music: Control+1 Charts, 2 Recently played, 3 Playlists, 4 Queue.
Control+M switches between Video and Music.

In any list, the first letter of a title jumps to it and Enter plays. Control+Q queues,
Control+L saves to Watch Later, Control+K likes, Control+P adds to a playlist,
Control+S subscribes, Control+G opens the channel, Control+C copies a link to share and
Control+D downloads. On a channel's page, Shift+Tab reaches the Tab box: Videos, Shorts,
Live and Playlists.

Shorts mode: Control+Shift+S plays Shorts one after another. Up and Down move between
them, each one repeats, Shift+Up and Shift+Down change the volume and Escape leaves.

Player: K plays and pauses, Left and Right seek, 0 to 9 jump through the video, T says the
time, Alt+U, Alt+C, Alt+D and Alt+Q open Up next, Comments, Description and Queue.
S skips a sponsor or other SponsorBlock segment, H jumps to the video's highlight.
D turns audio description on or off. Shift+Left and Shift+Right go to the previous and
next chapter; Alt+H lists the chapters, Alt+T shows the transcript, Alt+L the lyrics.
L reads lyrics aloud as they're sung, R starts a radio of songs like the one playing.
Alt+A lists every action. Escape goes back.

Anywhere: Control+Shift+V plays a YouTube link you copied, Control+Shift+B reports a
problem, Control+Shift+F suggests a feature, F2 opens Settings.


Audio description, chapters and transcript
------------------------------------------

Some videos have a second soundtrack where a narrator describes what is on screen.
TimePlayer plays it when there is one and says "With audio description"; D switches it, and
Settings (F2), Playback, can turn it off.

Some videos have more than one sound track: dubs in other languages, audio description, and
YouTube's "stable volume" version with the loud and quiet parts evened out. In the player,
Alt+A, Audio track lists them and switches for that video. Videos start with the original
sound; Settings (F2), Playback, can choose a dub in TimePlayer's language instead, or the
stable volume version.

Chapters come from the timestamps in a video's description. On a braille display, dots 7
and 8 mark where chapters start; a routing key on one goes to that chapter.

The transcript (Alt+T) shows a video's captions as lines you read with the arrow keys;
Enter plays from the line you are on.


Sound output, radio and lyrics
------------------------------

Settings (F2), Sound, chooses which speakers or headphones TimePlayer plays through, so your
screen reader can stay on another device, and can let the volume go up to 200 percent.
R in the player, or Control+R on a song in a list, starts a radio of songs like it.
Alt+L shows a song's lyrics (from LRCLIB); L reads timed lyrics aloud as they're sung.


Your YouTube account (optional)
-------------------------------

TimePlayer needs no account. If you want, Settings (F2), YouTube account, can use yours:
only for videos YouTube won't play without signing in (age-restricted, members-only), or
also to show your YouTube home, subscriptions, history and likes (Control+9) and to send
your likes and subscriptions to YouTube.

Videos for a channel's paying members say "Members only" in lists. They play only when
you're signed in with an account that is a member of that channel; otherwise TimePlayer
says so right away.

There are three ways to sign in, all on that page: "Sign in to YouTube" opens Google's own
sign-in page in a TimePlayer window, which closes by itself once you're signed in; "Import
a sign-in file" reads the file the Play in TimePlayer browser extension's "Export my YouTube
sign-in" button saves; with Firefox, "Read the sign-in from the browser" also works. The
sign-in is stored encrypted for your Windows user, only sent to youtube.com, and never
logged. Sign out erases it.

When the account is used for your home, subscriptions, history and likes, the same page can
keep TimePlayer and your account in step. Each of these is off until you turn it on:
- Put videos you play in your YouTube watch history.
- Add and remove Watch Later videos on YouTube too.
- At startup, bring in what's new from your account: subscriptions, history, likes, Watch
  Later and playlists.


Languages
---------

TimePlayer speaks English, Spanish, Romanian and Ukrainian. It follows the Windows language;
to choose, open Settings (F2), Speech and braille, Language, and restart TimePlayer.
Thank you to Stacy Carter for Ukrainian support.


Opening links from your browser and other apps
----------------------------------------------

Copy a YouTube link anywhere and press Control+Shift+V in TimePlayer to play it.
Playlist and mix links open the list, and channel links open the channel. Copy several
links at once and they play one after another.

The "Play in TimePlayer" browser extension (Chrome, Edge, Brave) adds a "Play in TimePlayer"
link after YouTube links on other websites, and Alt+Shift+P plays the YouTube page you are
on. Links go straight to TimePlayer without the browser asking first. If you added the
extension before version 1.11, remove the old one and add it again.
Settings (F2), Links and browser, has the steps to add it, a bookmark that works
without the extension, and "Register TimePlayer for links again" if links stop opening.
YouTube Music links open in Music.

Control+C asks whether to copy a YouTube link, which opens anywhere, or a TimePlayer link,
which opens straight in TimePlayer for people who have it. Settings, Links and browser,
can always use one of them instead.


Subscriptions, playlists and For You
------------------------------------

Everything an account would keep stays on this computer instead: subscriptions, likes,
playlists, Watch Later and history. Nothing is sent to Google unless you choose to use your
YouTube account (see above).

For You (Control+2) suggests videos from what you watch, like and subscribe to. Delete on
a video means not interested; Shift+Delete stops recommending that channel.

Playlists (Control+5) holds Liked videos and your own playlists. Paste a YouTube playlist
link into the search box to open it, and Save to Playlists keeps it. To find playlists,
choose Playlists in the "Search for" box next to the search box. The same box has Shorts,
Live, Newest first and Most viewed.


Bringing your YouTube data
--------------------------

Settings (F2), Import, has every way to bring your subscriptions, watch history, likes,
Watch Later and playlists into TimePlayer. The Import and export button in Playlists
(Control+5) and Channels (Control+4) opens the same page. The first time TimePlayer starts
with an empty library, it offers to take you there. What's already in TimePlayer stays, and
nothing is added twice.

- Sign in to YouTube and import: the quickest. Google's own sign-in page opens in a
  TimePlayer window; once you're signed in, TimePlayer reads your lists, closes the page
  and asks whether to stay signed in.
- Import from Google Takeout: if signing in doesn't work for you. "How to get a Google
  Takeout file" walks you through asking Google for the zip; then choose the zip Google
  sends you, without unzipping it. It brings subscriptions, playlists, liked videos and
  watch history.
- Import subscriptions from a file: NewPipe, LibreTube and Tubular exports, FreeTube
  profiles, OPML files, and Takeout's subscriptions.csv.
- Export subscriptions saves them for NewPipe, LibreTube, Tubular, FreeTube or an RSS reader.


Sound and music mode
--------------------

Settings (F2), Sound, has effects for TimePlayer's sound only: presets such as Music, Bass
boost, Headphones, Voice and podcasts, Night and Concert hall, and a custom sound with a
10-band equalizer. In the player, E and Shift+E switch presets.
Music has its own sections, no video, and its own sound preset. Songs keep playing while
you browse: Control+Space plays or pauses, Control+Shift+N and Control+Shift+P go to the
next and previous, Alt+P opens the player, and Escape returns to the lists.


SponsorBlock and dislikes
-------------------------

SponsorBlock skips sponsor reads automatically and tells you about other marked parts, such
as self-promotion, with how long they last; press S to skip one. Each kind can be set to skip,
tell you, or do nothing in Settings (F2), on the "SponsorBlock and dislikes" page.
Likes and estimated dislikes (from Return YouTube Dislike) are read at the top of the
description and when you press I in the player.


Downloads
---------

Control+D downloads the audio or video to Downloads\TimePlayer. With ffmpeg installed,
audio is saved as MP3 and video at full quality. Without it, audio is saved as M4A and
video as a single MP4. "Download all in this list" (also on Control+D) downloads a whole
playlist, channel tab or search into its own numbered folder. To install ffmpeg, open a command prompt and run:
    winget install Gyan.FFmpeg


Updates
-------

TimePlayer checks for a new version when it starts and every 6 hours while it's open (you can
turn both off in Settings, F2, Updates and help, "Check for TimePlayer updates at startup"),
and offers it with a list of what changed. It says nothing when there is no new version. The
offer waits until TimePlayer is the window in front and you aren't opening a video,
downloading, importing or in another TimePlayer window. If you choose No, that version isn't
offered again by itself. Choose Yes and it downloads the update, checks
that it really comes from TimePlayer's publisher, installs it and opens again by itself.
Settings, Updates and help, also has "Check for TimePlayer updates" to look right away.

When it starts, TimePlayer also looks for a message from its developer on TimePlayer's
website. If there's a new one, it's shown once in a window titled "Message about
TimePlayer", with the same wait as the update offer. Close or Escape closes it, and it isn't
shown again.


Problems and ideas
------------------

Press Control+Shift+B to report a problem, or Control+Shift+F to suggest a feature. Say
what happened or what you would like; a report can include TimePlayer's log, with your
Windows user name taken out. It goes privately to TimePlayer's developer, and no account
is needed.

TimePlayer updates its YouTube downloader (yt-dlp) by itself at startup and every 6 hours
while it stays open, and says so when a new version was installed. If videos stop playing,
"Update the YouTube downloader" in Settings, Updates and help, checks right away and says
which version you have. mpv comes with TimePlayer and is updated with TimePlayer's own
updates.


Uninstalling
------------

Installer: use Windows Settings, Apps, TimePlayer, Uninstall. Your library stays in
%LOCALAPPDATA%\TimePlayer; delete that folder to remove it too.
Portable: delete the folder.
If you installed the braille add-on, remove "TimePlayer Braille progress track" in NVDA's
Add-on Store, or untick it in TimePlayer's Settings first.


Third-party software
--------------------

TimePlayer is free software under the BSD Zero Clause License (see LICENSE.txt).
It includes mpv (GPL), yt-dlp (Unlicense) and the NVDA Controller Client (LGPL), which keep
their own licenses. See THIRD_PARTY_NOTICES.md for the components used in this program and
where to get their source code.

TimePlayer is dedicated to Jenni and Diana. The full dedication is at the top of
THIRD_PARTY_NOTICES.md.
