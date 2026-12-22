mod components;

use yew::prelude::*;
use components::{
    hero::Hero,
    screenshots::Screenshots,
    comparison::Comparison,
    reviews::Reviews,
    feedback::Feedback,
    social::Social,
};

#[function_component(App)]
fn app() -> Html {
    html! {
        <div class="app">
            <Hero />
            <Screenshots />
            <Comparison />
            <Reviews />
            <Feedback />
            <Social />
        </div>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
