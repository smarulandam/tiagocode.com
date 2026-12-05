use leptos::prelude::*;

use crate::application::domain::layout::MenuItem;

#[component]
pub fn SiteFooter(items: Vec<MenuItem>) -> impl IntoView {
    view! {
        <footer class="w-full bg-terminal-bg p-0">
            <div class="mx-auto flex w-full max-w-6xl items-center justify-between gap-4 border-t border-terminal-border py-4 font-jetbrains text-xs leading-[1.5] text-terminal-muted max-md:w-[calc(100%-2rem)] max-md:items-start max-md:flex-col max-md:py-3">
                <span>"Made with love by Santiago Marulanda · tiagocode.dev"</span>
                <nav aria-label="Footer navigation">
                    <ul class="m-0 flex list-none flex-wrap items-center justify-end gap-x-4 gap-y-2 p-0 max-md:justify-start">
                        {items.into_iter().map(|item| {
                            let href = item.url().to_string();
                            let title = item.title().to_string();
                            let target = if href.starts_with("mailto:") || !item.url().is_absolute() { "_self" } else { "_blank" };
                                view! { <li><a class="text-inherit no-underline hover:text-terminal-green" href=href target=target rel="noopener noreferrer">{title}</a></li> }
                        }).collect_view()}
                    </ul>
                </nav>
            </div>
        </footer>
    }
}
