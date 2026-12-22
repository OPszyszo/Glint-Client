use yew::prelude::*;
use serde::Deserialize;

#[derive(Deserialize, Clone, PartialEq)]
struct Review {
    author: String,
    cpu: String,
    launcher_before: String,
    fps_before: u32,
    fps_after: u32,
    text: String,
}

#[function_component(Reviews)]
pub fn reviews() -> Html {
    let data: Vec<Review> = serde_json::from_str(include_str!("../../data/reviews.json"))
        .expect("Failed to parse reviews.json");

    html! {
        <section class="reviews">
            <h2>{"Community Reviews"}</h2>
            <div class="review-list">
                { for data.iter().map(|r| html! {
                    <div class="review-card">
                        <h3>{&r.author}</h3>
                        <p class="review-meta">
                            {"CPU: "}{&r.cpu}{" | "}
                            {&r.launcher_before}{": "}{r.fps_before}{" FPS → "}
                            {"Glint: "}{r.fps_after}{" FPS"}
                        </p>
                        <p>{&r.text}</p>
                    </div>
                }) }
            </div>
        </section>
    }
}
