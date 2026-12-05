use leptos::prelude::*;

use crate::t;

#[component]
pub fn UnsupportedSection() -> impl IntoView {
    view! {
        <p class="text-center text-2xl font-poppins font-medium text-zeus dark:text-white/70">
            {t!("home:missing_section")}
        </p>
    }
}
