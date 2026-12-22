use yew::prelude::*;
use yew_icons::{Icon, IconId};

#[function_component(Hero)]
pub fn hero() -> Html {
    html! {
        <section class="hero">
            <h1>{"Glint"}</h1>
            <p>{"A lighter, faster Minecraft launcher that tunes itself to your PC."}</p>
            <div class="hero-actions">
                <a href="https://vyomagroup.online/docs/glint/" class="btn btn-primary">
                    <Icon icon_id={IconId::LucideExternalLink} width="20" height="20" />
                    {"Download"}
                </a>
            </div>
        </section>
    }
}
