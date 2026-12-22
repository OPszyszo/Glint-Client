use yew::prelude::*;
use serde::Deserialize;

#[derive(Deserialize, Clone, PartialEq)]
struct ComparisonEntry {
    launcher: String,
    fps: u32,
    cpu: String,
    gpu: String,
    notes: String,
}

#[function_component(Comparison)]
pub fn comparison() -> Html {
    let data: Vec<ComparisonEntry> = serde_json::from_str(include_str!("../../data/comparisons.json"))
        .expect("Failed to parse comparisons.json");

    html! {
        <section class="comparison">
            <h2>{"FPS Comparison"}</h2>
            <table>
                <thead>
                    <tr>
                        <th>{"Launcher"}</th>
                        <th>{"FPS"}</th>
                        <th>{"CPU"}</th>
                        <th>{"GPU"}</th>
                        <th>{"Notes"}</th>
                    </tr>
                </thead>
                <tbody>
                    { for data.iter().map(|e| html! {
                        <tr>
                            <td>{&e.launcher}</td>
                            <td>{e.fps}</td>
                            <td>{&e.cpu}</td>
                            <td>{&e.gpu}</td>
                            <td>{&e.notes}</td>
                        </tr>
                    }) }
                </tbody>
            </table>
        </section>
    }
}
