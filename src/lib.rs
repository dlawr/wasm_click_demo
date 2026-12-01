use wasm_bindgen::prelude::*;
use web_sys::window;

#[wasm_bindgen(start)]
pub fn main() -> Result<(), JsValue> {
    let document = window().unwrap().document().unwrap();

    let button = document.get_element_by_id("click-button").unwrap();

    let callback = Closure::wrap(Box::new(move || {
        web_sys::console::log_1(&"Button clicked!".into());
    }) as Box<dyn FnMut()>);

    button.add_event_listener_with_callback("click", callback.as_ref().unchecked_ref())?;

    callback.forget();

    Ok(())
}
