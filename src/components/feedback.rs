use yew::prelude::*;
use yew_icons::{Icon, IconId};

#[function_component(Feedback)]
pub fn feedback() -> Html {
    let form_url = "https://forms.gle/NrC1bUfXeKDfqVdGA";

    html! {
        <section class="feedback">
            <h2>{"Feedback"}</h2>
            <p>{"Share your experience and help us improve Glint."}</p>

            <a href={form_url} target="_blank" rel="noopener noreferrer" class="btn btn-primary">
                <Icon icon_id={IconId::LucideSend} width="20" height="20" />
                {"Send Feedback"}
            </a>

            <p class="moderating-note">
                {"Your forms is under moderating!"}
            </p>
        </section>
    }
}
