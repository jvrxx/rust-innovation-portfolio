use wasm_bindgen::prelude::*;
use web_sys::Element;
use yew::prelude::*;

#[function_component(App)]
fn app() -> Html {
    let count = use_state(|| 0);

    let onclick = {
        let count = count.clone();
        Callback::from(move |_| count.set(*count + 1))
    };

    html! {
        <div class="dashboard">
            <h1>{ "📊 Real-time Analytics Dashboard (Rust + WASM)" }</h1>
            <p>{ "Data points processed: " }{ *count }</p>
            <button {onclick}>{ "Refresh Data" }</button>
        </div>
    }
}

/// Dipanggil secara eksplisit dari `index.html` setelah `init()` selesai.
///
/// CATATAN: jangan pakai `#[wasm_bindgen(start)]` — atribut itu sudah deprecated,
/// dan kalau dikombinasikan dengan panggilan manual dari JS, app bisa ter-render
/// beberapa kali sekaligus.
#[wasm_bindgen]
pub fn run_app() {
    let document = web_sys::window()
        .expect("no global window found")
        .document()
        .expect("no document found");

    let root: Element = document
        .get_element_by_id("app")
        .expect("element with id 'app' not found");

    yew::Renderer::<App>::with_root(root).render();
}
