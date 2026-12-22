use yew::prelude::*;
use yew_icons::{Icon, IconId};

#[function_component(Social)]
pub fn social() -> Html {
    html! {
        <section class="social">
            <h2>{"Join the Community"}</h2>
            <div class="social-links">
                <a href="https://discord.gg/dg5XeQSbnv" target="_blank" rel="noopener noreferrer" class="social-link">
                    <Icon icon_id={IconId::SimpleIconsDiscord} width="32" height="32" />
                    <span>{"Discord"}</span>
                </a>
                <a href="https://www.tiktok.com/@glintclient" target="_blank" rel="noopener noreferrer" class="social-link">
                    <Icon icon_id={IconId::SimpleIconsTiktok} width="32" height="32" />
                    <span>{"TikTok"}</span>
                </a>
            </div>
        </section>
    }
}
