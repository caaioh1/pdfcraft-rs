//! LePDF's mark (the "Camadas" tile in `assets/app-icon/`) and its visible name. The picture comes from the
//! framework's SVG source, which bounds the decode and draws nothing for bytes it cannot read.

use craft::ui::contract::Show as _;
use craft::ui::display::{Picture, PictureSize};

/// The app's visible name. Folders, settings and the update identity keep `PdfCraft`.
pub(crate) const NAME: &str = "LePDF";

/// The mark, the same art as the app icon.
pub(crate) const MARK: &[u8] = include_bytes!("../../../assets/app-icon/pdfcraft-small.svg");

/// The square mark at `size`.
pub(crate) fn mark(ui: &mut egui::Ui, size: PictureSize) {
    let _ = Picture::svg(NAME.to_string(), MARK).extent(size).show(ui);
}

/// `text` with the old name swapped for [`NAME`]. Translation keys still say `PdfCraft`, so existing
/// translations keep matching; this is applied to their output.
pub(crate) fn named(text: &str) -> String {
    text.replace("PdfCraft", NAME)
}
