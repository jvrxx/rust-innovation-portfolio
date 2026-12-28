use yew::prelude::*;
use wasm_bindgen::prelude::*;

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

#[wasm_bindgen(start)]
pub fn run_app() {
    yew::Renderer::<App>::new().render();
}