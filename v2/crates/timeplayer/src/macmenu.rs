//! The Mac menu bar (report 6: Command+Q didn't quit and the menu bar was empty). macOS moves About,
//! Settings and Quit, by their standard IDs, into the TimePlayer menu, where Command+Comma and Command+Q
//! work; the rest are TimePlayer's own Playback and Help menus. In accelerators, "Ctrl" is Command on a Mac.

use timeplayer_core::i18n::t;
use wxdragon::prelude::*;

use crate::App;

/// wxID_PREFERENCES: macOS puts it in the TimePlayer menu as Settings.
const ID_PREFERENCES: i32 = 5022;
const PLAY_PAUSE: i32 = 9101;
const HELP_HERE: i32 = 9102;
const REPORT: i32 = 9103;
const SUGGEST: i32 = 9104;

pub fn install(frame: &Frame) {
    let playback = Menu::builder().build();
    playback.append(PLAY_PAUSE, &t("Play or pause"), "", ItemKind::Normal);
    playback.append(ID_PREFERENCES, &format!("{}\tCtrl+,", t("Settings...")), "", ItemKind::Normal);
    playback.append(ID_EXIT, &format!("{}\tCtrl+Q", t("Quit TimePlayer")), "", ItemKind::Normal);
    let help = Menu::builder().build();
    help.append(HELP_HERE, &t("Help for where you are"), "", ItemKind::Normal);
    help.append(REPORT, &t("Report a problem..."), "", ItemKind::Normal);
    help.append(SUGGEST, &t("Suggest a feature..."), "", ItemKind::Normal);
    help.append(ID_ABOUT, &t("About TimePlayer"), "", ItemKind::Normal);
    let bar = MenuBar::builder().append(playback, &t("Playback")).append(help, &t("Help")).build();
    frame.set_menu_bar(bar);
}

/// Runs a menu bar item; false when `id` isn't one of them.
pub fn handle(app: &mut App, id: i32) -> bool {
    match id {
        ID_EXIT => {
            // Closed just after this handler returns: the close handler, which saves the resume point and
            // history, needs the app, which is in use here.
            let frame = app.ui.frame;
            let timer = Timer::new(&frame);
            timer.on_tick(move |_| frame.close(true));
            timer.start(1, true);
            // A dropped Timer is destroyed and never ticks; this one is needed once, as TimePlayer quits.
            std::mem::forget(timer);
        }
        ID_PREFERENCES => app.open_settings(),
        ID_ABOUT => app.show_about(),
        PLAY_PAUSE => app.toggle_play_pause(),
        HELP_HERE => {
            let focus = app.focus();
            app.show_context_help(focus);
        }
        REPORT => app.show_report(false),
        SUGGEST => app.show_report(true),
        _ => return false,
    }
    true
}
