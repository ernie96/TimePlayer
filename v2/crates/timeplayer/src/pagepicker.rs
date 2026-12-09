#![cfg_attr(not(target_os = "macos"), allow(dead_code))]
//! On a Mac a tab strip shows only the tabs that fit its width, and VoiceOver reaches none of the others
//! (report 5: only the first Settings tab and video panel could be reached). There, a pop-up list of the
//! same pages goes under the tabs, so every page can be chosen.

use timeplayer_core::i18n::t;
use wxdragon::prelude::*;

/// A "Page:" label and pop-up list for `pages`, to add under them. Call once all pages are added.
pub fn new<W: WxWidget>(parent: &W, pages: &Notebook, name: &str) -> BoxSizer {
    let label = StaticText::builder(parent).with_label(&t("Page:")).build();
    let picker = Choice::builder(parent).build();
    picker.set_name(name);
    for i in 0..pages.get_page_count() {
        picker.append(&plain(&pages.get_page_text(i).unwrap_or_default()));
    }
    let book = *pages;
    sync(&picker, &book);
    picker.on_selection_changed(move |e| {
        if let Some(i) = e.get_selection().and_then(|i| usize::try_from(i).ok()) {
            book.set_selection(i);
        }
    });
    // The page may have changed by key or by TimePlayer since the list last had focus.
    let list = picker;
    picker.on_set_focus(move |e| {
        sync(&list, &book);
        e.skip(true);
    });
    let row = BoxSizer::builder(Orientation::Horizontal).build();
    row.add(&label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 6);
    row.add(&picker, 1, SizerFlag::Expand, 0);
    row
}

fn sync(picker: &Choice, pages: &Notebook) {
    if let Ok(i) = u32::try_from(pages.selection()) {
        picker.set_selection(i);
    }
}

/// A tab's text without its access-key marker: "C&hapters" becomes "Chapters", "&&" stays one "&".
fn plain(text: &str) -> String {
    text.replace("&&", "\u{1}").replace('&', "").replace('\u{1}', "&")
}

#[cfg(test)]
mod tests {
    use super::plain;

    #[test]
    fn tab_text_loses_its_access_key_marker() {
        assert_eq!(plain("C&hapters"), "Chapters");
        assert_eq!(plain("Q&&A &Page"), "Q&A Page");
    }
}
