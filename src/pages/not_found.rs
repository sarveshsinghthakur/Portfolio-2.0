use crate::icons::Icon;
use leptos::prelude::*;

#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <div class="notfound">
            <div class="notfound-card">
                <p class="notfound-code"><Icon name="compass"/>"404"</p>
                <h1 class="notfound-title">"Page not found"</h1>
                <p class="notfound-text">
                    "The page you tried to open does not exist in this portfolio."
                </p>
                <a class="btn btn-crimson" href="/">
                    <Icon name="house"/>
                    "Return to Home"
                </a>
            </div>
        </div>
    }
}
