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
            <h1>{ "📊 Real-time Analytics Dashboard" }</h1>
            <p>{ "Data points processed: " }{ *count }</p>
            <button {onclick}>{ "Refresh Data" }</button>
        </div>
    }
}

fn main() {
    yew::start_app::<App>();
}