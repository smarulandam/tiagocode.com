use leptos::prelude::*;
use leptos_router::components::A;

#[component]
pub fn Pill(
    text: String,
    #[prop(default = "")] class: &'static str,
    #[prop(default = false)] terminal_filter: bool,
    #[prop(default = false)] terminal_filter_active: bool,
    #[prop(optional)] emoji: String,
    #[prop(optional, default = String::new())] link: String,
) -> impl IntoView {
    let content = view! {
        <span class="mr-2" class:hidden=move || emoji.is_empty()>{emoji.clone()}</span>
        <span class="inline-block font-mono text-sm">
            {text}
        </span>
    };
    let class = if terminal_filter {
        let state_class = if terminal_filter_active {
            "border-terminal-green/45 bg-terminal-green-dim text-terminal-green"
        } else {
            "border-terminal-border bg-terminal-elevated text-terminal-muted"
        };
        format!(
            concat!(
                "inline-flex items-center overflow-hidden rounded border ",
                "px-[0.6rem] py-[0.3rem] text-xs ",
                "transition-[color,background-color,border-color] duration-[140ms] ",
                "hover:text-terminal-text max-md:px-2 max-md:py-0.5 ",
                "{} {}"
            ),
            state_class, class
        )
    } else {
        format!(
            concat!(
                "inline-block px-4 py-2 me-2 rounded-full border border-black/20 ",
                "border-dashed text-zeus hover:bg-sheengold/70 transition ",
                "ease-linear duration-100 {}"
            ),
            class
        )
    };

    view! {
        <div class=class>
            {if link.is_empty() {
                content.into_any()
            } else if link.starts_with('/') {
                view! { <A href=link>{content}</A> }.into_any()
            } else {
                view! { <a href=link>{content}</a> }.into_any()
            }}
        </div>
    }
}
