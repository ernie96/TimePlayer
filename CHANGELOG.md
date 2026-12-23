# Changelog

The release workflow publishes the section for each version as its release notes, and
TimePlayer reads them out when it offers that update. Keep each entry short and plain.

## 2.0.12

- Fixed: a video could stop after about a minute, sometimes sooner, with no message. YouTube at times serves only the first minute of the stream addresses it gives its apps and refuses the rest. TimePlayer now checks that a stream is served to its end, and when it isn't, plays YouTube's HLS version of the video instead. Played that way, the sound is AAC at about 128 kbit/s and there is no stable volume track.

## 2.0.11

- Fixed on Mac: with a video playing, TimePlayer could stop answering keys. Drawing each frame waited for the screen's refresh and could take up the whole of TimePlayer's time. It no longer waits, it skips a frame when drawing would leave no time for keys, and video uses mpv's lighter drawing settings. This hasn't been tried on a real Mac yet.
- Mac: TimePlayer now has a menu bar. The TimePlayer menu has About, Settings (Command+Comma) and Quit (Command+Q, which did nothing before); Playback has Play or pause; Help has help for where you are, Report a problem and Suggest a feature.
- Fixed on Mac: only the first page of Settings and the first of the video panels (Up next) could be reached, because a Mac shows only the tabs that fit and VoiceOver finds no others. Under the tabs there is now a Page pop-up list of every page.

## 2.0.10

- Intel Macs: TimePlayer-macOS-Intel.zip, for Intel Macs with macOS 15 or later. It carries its own mpv as the Apple silicon version does, and updates itself from the Intel download. Like the rest of the Mac version, it has had little testing, and so far only on GitHub's build machines. Those are virtual Macs without graphics acceleration, so there it plays the sound of videos only; video inside the window on a real Intel Mac hasn't been tried yet.
- Fixed on Mac: on a Mac whose graphics can't draw video in time (no graphics acceleration), TimePlayer stopped answering as soon as a video started. It now plays the sound only there and stays usable.
- Linux: with Linda (NVDA for Linux) running, everything TimePlayer says now goes to Linda, including captions and lyrics read aloud and what TimePlayer says while another window is in front. Before, those went through Speech Dispatcher, in another voice than Linda's (or not at all without one), because the library TimePlayer uses for that knows Orca but not Linda. What TimePlayer said while it was in front already reached Linda. This hasn't been tried with Linda itself yet, so reports are welcome.
- Linux: the braille progress add-on now works with Linda too. TimePlayer offers it when Linda has been used on the computer, and installs it into Linda's add-ons; restart Linda once afterwards. It shows the lower g on the braille display, the routing keys seek, and Control+Shift+D switches it, as the NVDA add-on does on Windows, which is unchanged. It hasn't been tried with Linda and a braille display yet; Linda needs BRLTTY running for braille.
- The Mac version now carries mpv 0.42 from Homebrew (before: mpv 0.40), and Windows gets the mpv build of 7 December 2026 (mpv 0.42) and yt-dlp 2026.12.06. The libraries TimePlayer is built from are updated too.

## 2.0.9

- Members-only videos are now marked "Members only" in lists, read after the channel's name. TimePlayer takes this from YouTube's badge, and remembers each video YouTube refused as members-only, so What's New and channel pages, which have no badge, say it too.
- Playing a members-only video no longer runs through every source for about 18 seconds and then fails with "unrecognized file format". TimePlayer now knows within a second. If you're signed in (Settings, YouTube account, used for restricted videos), it tries your sign-in, which works when your account is a member. Otherwise it says the video is only for the channel's members. In the queue, it's skipped with that reason, and autoplay doesn't pick members-only videos.

## 2.0.8

- Fixed: since 2.0.7, seeking with the arrow keys or the number keys could hang for several seconds. YouTube sends these links slowly when the player asks for everything from one point on, but quickly when asked in pieces of a few megabytes, so TimePlayer now fetches them in pieces. In a test, starting a 1080p video in its middle took about 1 second instead of about 5.
- Fixed: channels often said "Could not load the channel. Channel feed returned HTTP 503." YouTube's channel feed often answers that and then works a moment later. TimePlayer now asks up to three times, and if the feed still fails, it reads the channel's uploads from YouTube instead. This also helps What's New and For You.

## 2.0.7

- Videos now start from YouTube's own servers first, the way YouTube's iPhone and Vision Pro apps get them, before TubeRepair, Invidious and yt-dlp are tried. This is usually faster and gets every quality, up to the one set in Settings.
- Audio track: when a video has more than one sound track (dubs in other languages, audio description, or YouTube's stable volume version), Alt+A, Audio track in the player switches it for that video. Videos start with the original sound, not a dub YouTube picked. Settings, Playback can choose a dub in TimePlayer's language instead, or the stable volume version.
- If a video stops with an error partway, for example after a long pause when YouTube's link has expired, TimePlayer gets a fresh link and carries on from the same place instead of showing an error.
- Channel links (youtube.com/@name, /channel/, /c/ and /user/) open the channel, from Control+Shift+V, the search box, the bookmark and timeplayer:// links. The browser extension still passes on only video and playlist links.
- Mix links (playlists starting with RD) now open their list instead of saying the playlist couldn't be loaded.
- Several links copied or pasted at once play one after another: videos, the videos of playlists and mixes, and channels' latest uploads, in the order pasted.
- Settings, Updates and help has About TimePlayer.
- The stream links from YouTube's apps, the choice of sound track, mixes and channel links use code ported from lib_YTPYP by Aman Kumar Gupta (MIT License), the core of the foo_ytpyp component for foobar2000.

## 2.0.6

- Fixed: the title bar and Now playing could show another video's title. When TubeRepair's search didn't find the exact video, TimePlayer took the first result, or even a related video, as this one's details. Details that arrive after you've moved on to another video are now ignored too.
- Fixed: chapters often didn't appear. The description used for them was often only its first lines (from TubeRepair), or the last video's length cut them off. TimePlayer now takes the full description from YouTube and recounts the chapters once the real length is known.
- Fixed: captions from YouTube's own player didn't show or read aloud, because they came in a format mpv can't read. Age-restricted videos now find their captions with your YouTube sign-in. Opening the Transcript tab before the captions were found no longer says the video has none.
- The YouTube Home, Subscriptions, History, Liked and Watch later lists load more videos as you arrow toward the end, as YouTube's own apps do. Before, they stopped after the first page, often 16 videos or fewer.
- yt-dlp is now checked every 6 hours while TimePlayer is open, as well as at startup, and TimePlayer says when it installed a new version. "Update the YouTube downloader" in Settings now says whether it updated or was already up to date. mpv comes with TimePlayer and is updated with it.

## 2.0.5

- Fixed: an update could download and then never install, asking again every time. Opening TimePlayer while it was already open left a hidden copy running, which kept the program file in use. That copy now closes right away, and the installer closes any copy left running from before.

## 2.0.4

- TimePlayer shows a message from its developer once, if there's a new one on TimePlayer's website. It waits until TimePlayer is the window in front and nothing is opening or downloading, and each message is shown only once.
- Fixed on Windows: long comments were cut off after about 260 characters, both on screen and for screen readers. Comments are now read and shown in full. The comments still work as a tree: Right arrow opens a comment's replies, Left closes them, and screen readers say the level and whether replies are open.
- Fixed on Windows: Up arrow and Page Up lowered the sound sliders in Settings (equalizer, bass boost, clarity, stereo width). They now raise them, as in TimePlayer 1.
- "Reply from", "channel owner", "Pinned" and reply counts in comments are now translated.

## 2.0.3

- Mac: the video now shows inside TimePlayer's window. TimePlayer.app carries its own mpv, so nothing needs installing. It now needs macOS 15 or later. Mac video has so far been checked only on GitHub's build machine, not on a Mac someone uses.
- Linux: the video now shows inside TimePlayer's window, and TimePlayer uses X11 (XWayland on Wayland desktops) so it can. The AppImage carries its own mpv for systems without one; the system's mpv is used when there is one.
- mpv never opens a window of its own: where it can't draw inside TimePlayer, it plays sound only.
- Fixed: on systems with mpv 0.37 (such as Ubuntu 24.04), nothing would play.

## 2.0.2

- TimePlayer for Mac (TimePlayer-macOS.zip, Apple silicon, macOS 13 or later) and Linux (TimePlayer-x86_64.AppImage). Both need mpv installed: on Mac with Homebrew (brew install mpv), on Linux from your package manager. They are new and have had little testing; reports are welcome.
- Captions read aloud now say only what's new. YouTube's automatic captions repeat the line before each new one, and TimePlayer used to read both, so you heard half of a line again with the next.
- Captions and sung lyrics go straight to your screen reader (NVDA, JAWS, Narrator, VoiceOver or Orca), even while TimePlayer is in front, so fast captions are no longer skipped.
- Fixed on Linux: closing Report a problem left focus nowhere; it now goes back where it was.

- Fixed: downloading a video whose title has characters such as curly quotes failed with "yt-dlp was unable to process the video". yt-dlp couldn't write its progress for that title; it now writes its output as UTF-8.
- Downloads take a video's audio-described track when it has one and audio description is on (D in the player, or Settings, Playback), as playback does. Audio and video downloads both do; a video download without ffmpeg can't, since it's a single file with its sound built in.

## 2.0.1

- TimePlayer now also checks for a new version every 6 hours while it's open, not only when it starts. It says nothing unless there is one, and it waits to ask until TimePlayer is the window in front, no video is opening, no download or import is running and no other TimePlayer window (Settings, sign-in, report) is open. Saying No means that version isn't offered again by itself. "Check for TimePlayer updates at startup" in Settings turns both checks off.
- Settings has a new Import page with every way to bring in your YouTube data: signing in to YouTube, Google Takeout, and subscription files from NewPipe, LibreTube, Tubular, FreeTube and OPML. Playlists and Channels have an Import and export button that opens it, in place of their separate import buttons.
- The first time TimePlayer starts with an empty library, it asks whether you'd like to bring in your YouTube data, and takes you to the Import page if so.
- Settings, YouTube account, has a Sign in to YouTube button (Google's own page) and can keep TimePlayer and your account in step: put videos you play in your YouTube history, add and remove Watch Later videos on YouTube too, and bring in what's new from your account at startup. Each is off until you turn it on.
- The sign-in and import instructions now cover every way, not only the browser extension, and the Google Takeout steps are translated.
- Fixed: the screen reader called the main list "Featured" in every section; it now says the section's name.
- Fixed: Tab stopped on a blank "panel" after the section tabs and in the player.

## 2.0.0

- TimePlayer is rebuilt in Rust with wxWidgets, so it can later run on Linux and macOS too. This release is for Windows only.
- Your settings, library, history, playlists and YouTube sign-in carry over; nothing needs to be set up again. The keys, menus and help are the same as before.
- Settings, Updates and help, has donation links (PayPal and Ko-fi), TimePlayer's website, the Telegram announcements channel and contact details.
- The Visual C++ runtime it needs comes with it, so nothing else has to be installed.
- Differences from 1.x: the main window stays disabled while Settings is open, and the region list holds the regions YouTube has charts for.
- If something worked in 1.x and doesn't now, Control+Shift+B reports it.

## 1.12.1

- Importing by signing in to YouTube now shows a progress window: which of the five steps it is on (subscriptions, history, liked videos, Watch Later, playlists), how many it has found so far, and a Cancel button. Each new step is said once; F1 in the window says where it is.
- Fixed: downloading an age-restricted video failed with "YouTube requires browser cookies or authentication", even when it played. Downloads now use your YouTube sign-in the same way playback does, when you have one and Settings, YouTube account, allows it. Without one, TimePlayer says where to sign in.

## 1.12.0

- Import by signing in to YouTube (Playlists, Control+5): Google's sign-in page opens in a small window. Once you're signed in, the window closes and TimePlayer reads your subscriptions, watch history, liked videos, Watch Later and playlists from YouTube, without a Google Takeout zip. Afterwards it asks whether to stay signed in; choose No and the sign-in is erased, and the imported lists stay. The window's browser data is deleted when it closes. It needs the Microsoft Edge WebView2 Runtime, which Windows 10 and 11 usually have.
- The "Search for" box has Live, Newest first and Most viewed, using YouTube's own search filters.
- Fixed: video downloads could fail with "Requested format is not available" when ffmpeg wasn't installed. YouTube now hides some formats behind a puzzle that yt-dlp solves with a JavaScript program. TimePlayer uses Deno or Node if you have one; otherwise it downloads QuickJS (about 2 MB, checked against a fixed checksum) the first time it starts.

## 1.11.0

- Audio description: when a video has a described soundtrack (a narrator says what is on screen), TimePlayer plays it and says "With audio description" once. D in the player switches it; Settings, Playback, can turn it off.
- Chapters: read from the timestamps in a video's description. Shift+Left and Shift+Right move between chapters, T says which one you're in, Alt+H lists them, and Settings can say each one as it starts. On a braille display, dots 7 and 8 mark where chapters start, and a routing key on one goes to that chapter (the NVDA add-on updates itself; restart NVDA once).
- Transcript (Alt+T in the player): the captions as a document you read line by line; Enter plays from that line.
- Sound output: choose the speakers or headphones TimePlayer plays through (Settings, Sound, or the Actions menu's Sound), so the screen reader can stay on another device. Volume boost lets Up go to 200 percent for quiet videos.
- Radio: R in the player, or Control+R on a song in a list, plays songs like it, and more follow when they run out.
- Lyrics (Alt+L in the player), from LRCLIB. L reads timed lyrics aloud as they're sung, like captions.
- Optional YouTube account (Settings, YouTube account). Off unless you choose it. Signed in, TimePlayer can play age-restricted and members-only videos, and, if you like, show your YouTube home, subscriptions, history, liked videos and Watch Later (Control+9) and send your likes and subscriptions to YouTube. Sign in with the browser extension's new "Export my YouTube sign-in" button, a cookies file, or Firefox. The sign-in is stored encrypted, only sent to youtube.com, and never logged.
- Shorts mode: Control+Shift+S plays Shorts one after another, from the list you're in, your subscriptions, or a search. Up and Down move between them, each one repeats until you move on, and the next one is loaded ahead so it starts at once. Shift+Up and Shift+Down change the volume; Escape leaves. "Shorts" is also a choice in the Search for box.
- Channel tabs: on a channel's page, Shift+Tab reaches the new Tab box: Videos, Shorts, Live and Playlists.
- Download a whole list: Control+D, "Download all in this list as audio" or "as video", downloads every video in a playlist, a channel tab or search results into its own numbered folder in Downloads\TimePlayer, one after another. Cancel downloads stops them.
- The browser extension now talks to TimePlayer directly: links go straight to TimePlayer, with no "Open TimePlayer?" question from the browser. The extension has a fixed identity for this, so if you added it before, remove the old one in the browser's extensions page and load it again (Settings, Links and browser, has the steps).
- Fixed: "No description." and the dislike note in the Description panel were always in English.
- Fixed: audio from yt-dlp could, rarely, be a video's described track by accident.

## 1.10.0

- Quieter, with help when you want it. F1 now says, in a sentence or two, where you are and the keys that matter most there, without opening a window; Control+F1 opens the full help for that place. TimePlayer says "Press F1 for help" when it starts, and an empty section just says it's empty: F1 tells you how to fill it.
- In lists, the first letter of a title now jumps to it. Before, the first letter of "New", "Watched" or "Playlist" was used.
- A new Settings page, Links and browser, has step-by-step help for adding the Play in TimePlayer browser extension, a button to copy the extension's folder location, the browser bookmark, the Control+C sharing choice, and "Register TimePlayer for links again" if links stop opening in TimePlayer.
- The installer speaks Romanian and Ukrainian too, as well as English and Spanish.
- Fixed: the Featured section's name was always in English.
- The user guide and README are up to date again (the guide still said Control+2 for Featured; it's Control+1).

## 1.9.0

- Report a problem: press Control+Shift+B (or Settings, Updates and help, Report a problem), say what went wrong, and send it, with TimePlayer's log if you like. It goes privately to TimePlayer's developer; no account is needed, and your Windows user name is taken out of the log.
- Suggest a feature: press Control+Shift+F (or Settings, Updates and help, Suggest a feature) and describe your idea. It also goes privately to TimePlayer's developer.
- TimePlayer speaks Spanish. Choose it in Settings, Speech and braille, or let it follow Windows.
- Open YouTube links in TimePlayer from other apps. A browser extension (Chrome, Edge and other Chromium browsers) adds "Play in TimePlayer" after YouTube links on websites such as Reddit or webmail, or makes them open in TimePlayer directly; on YouTube, use its toolbar button, Alt+Shift+P or the context menu. Its idea comes from the Open in RedditForBlind extension.
- Without the extension: a bookmark (Settings, Updates and help, "Copy the browser bookmark"), timeplayer:// links, or "TimePlayer.exe <link>". Control+Shift+V still plays a copied link.
- A link from elsewhere goes to the TimePlayer that's already open and brings it to the front. Only YouTube videos and playlists are accepted from outside, and Settings can turn timeplayer:// links off.
- YouTube Music links (music.youtube.com) work everywhere links do, and switch TimePlayer to Music.
- Sharing with Control+C or Control+Shift+C now asks: a YouTube link, which opens anywhere, or a TimePlayer link, which opens straight in TimePlayer for people who have it. Settings, Updates and help, "Control+C shares" can skip the question.
- Fixed: searching for a word that happens to be 11 letters long, such as "taylorswift", tried to play it as a video instead of searching.
- Fixed: in the player, the Applications key opened the Actions menu and closed it again at once. It now stays open, like Alt+A.
- Fixed: Ukrainian seemed to be missing from Settings, Language, because many English voices read Cyrillic letters as nothing. Each language is now also named in the language TimePlayer is using, for example "Українська (Ukrainian)".
- Menus and Settings pages no longer have two items on the same underlined letter, in any language (in English: Add to playlis_t and Cop_y share link in the list menu, and Download audio (_MP3) and (M_4A)).
- Fixed: the OK and Cancel buttons when naming a playlist were always in English.
- Tidier inside: about 1,900 lines of code nothing used are gone, including the old Piped backend, unused settings and the console logger, which a window app never shows.

## 1.8.0

- TimePlayer can tell you at startup how many times it has been run on your computer. Turn this off in Settings, Updates and help.
- You can also add your runs to a shared total for everyone, and hear that total too. TimePlayer asks once at startup. Each start adds 1 to a public counter (Abacus); nothing else is sent, not your name, your computer or what you watch. Change it in Settings, Updates and help.

## 1.7.1

- Fixed: updates could fail silently when a second TimePlayer window was open (for example, if TimePlayer was started twice). The installer won't replace TimePlayer while any copy runs, so the old version simply came back. Now TimePlayer runs once: starting it again brings the open window to the front.
- Before installing an update, TimePlayer checks for other open copies and tells you to close them. If the installer fails for any other reason, TimePlayer tells you at its next start instead of quietly reopening the old version.

## 1.7.0

- TimePlayer speaks Romanian and Ukrainian. Choose the language in Settings, Speech and braille (it follows Windows by default); it applies after a restart. Everything is translated: what TimePlayer says, the screens, the menus and F1 help, with the right word forms for counts ("1 videoclip, 25 de videoclipuri", "1 канал, 3 канали, 5 каналів").
- Thank you to Stacy Carter for Ukrainian support.
- Faster on older computers: the player's position is passed on four times a second instead of on every video frame, long queues update only the rows that change, lists reuse their rows while scrolling, and Music no longer starts a separate caption lookup for every song.
- Importing a large Google Takeout zip (with uploaded videos) no longer loads the whole file into memory.
- Safer updates: the update helper now handles curly apostrophes in Windows user names (such as O’Brien) correctly, and the bundled player (mpv) is checked against its published checksum when downloaded.
- Logs no longer record full video stream addresses, which can contain your internet address. Logs are often shared when reporting problems.
- Fixed a memory leak when the player restarts after a crash.
- Fixed: the first section's announcement could be silenced if you switched sections while Featured was still loading at startup.

## 1.6.0

- Music is now its own mode: Control+M switches the whole app between Video and Music. Music has its own sections: Control+1 Charts, 2 Recently played, 3 Playlists and 4 Queue.
- In Music, songs keep playing while you browse. A Now playing bar shows what's on. Control+Space plays or pauses, Control+Shift+N and Control+Shift+P go to the next and previous, and the keyboard's media keys work. Alt+P opens the player, and Escape returns to the lists without stopping.
- The music player has no video area; Up next, Description and Queue fill the window.
- Switching to Video while a song plays opens it in the video player.
- Songs that can't be played no longer stop a playlist. TimePlayer says "Skipped" with the title and moves on to the next song; three in a row stop the queue with an explanation.
- A video YouTube won't play (removed, private or blocked where you are) is reported in about 10 seconds instead of 25 or more, and the message says why.
- Playback problems are announced once instead of twice.
- Thank you, Jenni, for the logs that found the skipping, waiting and double-announcement problems above.

## 1.5.0

- Search from anywhere: press slash (or Control+F). Results open as their own page, and Alt+Left goes back. The Search tab is gone.
- Sections are now Control+1 Featured, 2 For You, 3 What's New, 4 Channels, 5 Playlists, 6 Watch Later, 7 History and 8 Queue. Tab stays inside the section you're in, and F6 moves between the search box, the sections and the list.
- The video player is simpler: Back, Actions, Play, Previous, Next and Mute. Everything else is in the Actions menu (Alt+A or the Applications key), and every shortcut still works.
- Fixed: Shuffle and Play all froze TimePlayer on long playlists.
- Fixed: playing something new now starts a fresh queue instead of adding to the old one. Autoplay and Next still continue the current queue.
- Fixed: error messages can now be read. F6 reaches the reason, Retry and Dismiss, and a message always says what went wrong.
- Fixed: results from the YouTube downloader could occasionally be cut short.

## 1.4.0

- Sound effects for TimePlayer only, never the rest of Windows: equalizer, bass boost, clarity, stereo width, room ambience, headphone crossfeed, a compressor and volume leveling.
- Sound presets: Music, Bass boost, Headphones, Voice and podcasts, Night, Concert hall and Loudness, plus your own Custom sound. In the player, E and Shift+E switch presets.
- Music mode, Control+M: no video, which saves processing power and battery, and its own sound preset.
- Settings has a new Sound page.
- Fixed: in Settings, screen readers said "TimePlayer.Wpf.ViewModels.SegmentCategorySetting, data item" before each SponsorBlock choice. They now read just the setting.

## 1.3.0

- SponsorBlock: sponsor reads are skipped automatically, and other marked parts such as self-promotion are announced with how long they last. S skips the part playing now, H jumps to the video's highlight. Each kind can be set to skip, tell you, or do nothing.
- Likes and estimated dislikes from Return YouTube Dislike, at the top of the description and when you press I.
- Settings is now split into pages: Playback, Speech and braille, Library, SponsorBlock and dislikes, and Updates and help. Control+Tab moves between them.
- New settings: how far the arrow keys seek, how much Up and Down change the volume, and the region chosen from a list of countries.
- Screen readers now hear the name of every list in Settings; before, they only heard "combo box". Video quality reads as "720p, HD" instead of "P720".
- Hide Shorts now also hides them in Featured.
- Enter no longer closes Settings by accident; Escape still does.
- Fixed: "Not interested" could freeze TimePlayer while For You was still loading.

## 1.2.2

- Fixed "GitHub answered 404" when checking for updates. Copies first installed from an early test build had saved a placeholder update address in their settings, which kept pointing at a place that doesn't exist. TimePlayer now ignores that address and always finds official updates.

## 1.2.1

- Featured shows the right videos again. YouTube retired its Trending page, which left the old lists short and mixed up. Music is now the top 100 music videos for your region, Gaming is this week's gaming videos, and Movies is this week's most watched trailers. Trending mixes what YouTube features for music, sports, news and gaming. Music, Gaming and Movies keep loading as you reach the end.
- New Featured categories: News, Sports and Live.

## 1.2.0

- For You (Control+8): videos picked from what you watch, like and subscribe to, worked out on your computer. Delete means not interested; Shift+Delete stops recommending a channel.
- Playlists (Control+9): Liked videos, your own playlists, and YouTube playlists. Control+K likes a video, Control+P adds it to a playlist. Play all and Shuffle play a whole playlist.
- Paste a YouTube playlist link to open it, and save it to your Playlists. Searches can find playlists too: choose Playlists in the Find box.
- Import from Google Takeout now brings your playlists, liked videos and watch history as well as your subscriptions.
- More search results now load correctly; before, "more" could load a differently filtered list.

## 1.1.0

- TimePlayer now updates itself. It checks for a new version when it starts, tells you what changed, and installs it if you choose Yes. Updates are signed, and TimePlayer refuses any download that is not signed by its publisher.
- Settings has "Check for TimePlayer updates" and an option to turn off the startup check.

## 1.0.1

- Playing a video again in the same session now continues where you left off.
- Videos whose stream comes without captions now get their captions looked up separately. C says plainly when a video has none.
- More reliable with NVDA: the braille add-on no longer queries NVDA ten times a second, and captions are spoken without making TimePlayer wait on NVDA.

## 1.0.0

- First release: search, Featured, What's New, Channels, History, Watch Later and Queue; Up next with autoplay; comments with replies; downloads; share links; braille progress through NVDA.
