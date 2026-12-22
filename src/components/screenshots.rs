use yew::prelude::*;

#[function_component(Screenshots)]
pub fn screenshots() -> Html {
    let shots = vec![
        "/glint-site/screenshots/home.png",
        "/glint-site/screenshots/library.png",
        "/glint-site/screenshots/shaders.png",
    ];

    html! {
        <section class="screenshots">
            <h2>{"Screenshots"}</h2>
            <div class="screenshot-grid">
                { for shots.iter().map(|src| html! {
                    <img src={src.to_string()} alt="Glint screenshot" class="screenshot" />
                }) }
            </div>
        </section>
    }
}
