use crate::preferences::ExplorerSettings;
use crate::explorer::row::solid;
use flowmango::Canvas;
use flowmango::GameObject;

pub fn setup(cv: &mut Canvas, s: &ExplorerSettings, vh: f32) {
    let w = s.effective_w();
    let mut o = GameObject::build("explorer_bg")
        .position(s.x, s.y)
        .size(w, vh)
        .tag("explorer_chrome")
        .finish();
    o.set_image(solid(w, vh, s.bg()));
    cv.add_game_object("explorer_bg".into(), o);
}