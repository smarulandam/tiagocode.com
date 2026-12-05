use leptos::either::Either;
use leptos::prelude::*;

use crate::application::domain::article::ContentTableItem;

#[component]
pub fn ArticleContentTable(
    items: Vec<ContentTableItem>,
    articles_path: String,
    language: String,
) -> impl IntoView {
    let first_level = items.iter().map(|item| item.level).min().unwrap_or(1);
    let desktop_table_of_contents_items = items.clone();
    let mobile_table_of_contents_items = items.clone();
    let total_table_of_contents_items = items.len();
    let is_spanish = language == "es";

    let (is_mobile_table_of_contents_open, set_is_mobile_table_of_contents_open) = signal(false);

    if total_table_of_contents_items == 0 {
        Either::Left(view! { <></> })
    } else {
        Either::Right(view! {
            <>
                <aside class="hidden min-w-0 lg:block">
                    <div class="flex flex-col gap-3 rounded-lg border border-terminal-border bg-terminal-surface p-5">
                        <div data-article-toc-header class="flex items-center justify-between gap-3 border-b border-terminal-border pb-2.5">
                            <p class="font-jetbrains text-xs font-semibold text-terminal-green">
                                <span class="text-terminal-amber">"$"</span>
                                {if is_spanish { " cat ./contenido.md" } else { " cat ./toc.md" }}
                            </p>
                            <span class="font-jetbrains text-xs font-medium uppercase tracking-wide text-terminal-muted">
                                {if is_spanish { "En esta página" } else { "On this page" }}
                            </span>
                        </div>
                        <nav aria-label="Article table of contents" class="flex flex-col gap-1.5 font-instrument text-xs leading-normal">
                            {desktop_table_of_contents_items
                                .into_iter()
                                .enumerate()
                                .map(|(index, item)| {
                                    let level = display_level(item.level, first_level);
                                    let item_index = index.to_string();
                                    let title = item.title;
                                    let is_disabled = item.id.is_none();
                                    let level_class = match level {
                                        1 => "px-2",
                                        2 => "pl-5 pr-2",
                                        _ => "pl-8 pr-2",
                                    };
                                    let class = format!(
                                        "article-table-of-contents-item flex items-start rounded py-1 {level_class} transition-colors hover:bg-terminal-elevated hover:text-terminal-text{}",
                                        if is_disabled { " is-disabled" } else { "" }
                                    );

                                    match item.id {
                                        Some(id) => {
                                            let href = format!("#{id}");

                                            Either::Left(view! {
                                                <a href=href class=class data-article-table-of-contents-index=item_index>
                                                    <span aria-hidden="true" class="mr-1 shrink-0 text-terminal-amber" class:hidden=level == 1>"↳"</span>
                                                    <span class="article-table-of-contents-label min-w-0 flex-1">{title}</span>
                                                </a>
                                            })
                                        }
                                        None => Either::Right(view! {
                                            <span class=class data-article-table-of-contents-index=item_index aria-disabled="true">
                                                <span aria-hidden="true" class="mr-1 shrink-0 text-terminal-amber" class:hidden=level == 1>"↳"</span>
                                                <span class="article-table-of-contents-label min-w-0 flex-1">{title}</span>
                                            </span>
                                        }),
                                    }
                                })
                                .collect_view()}
                        </nav>
                        <div class="flex items-center justify-between border-t border-terminal-border pt-2.5 font-jetbrains text-xs">
                            <a href=articles_path.clone() class="text-terminal-cyan transition-colors hover:text-terminal-green">
                                {if is_spanish { "← todos los artículos" } else { "← all articles" }}
                            </a>
                            <a href="#top" class="text-terminal-muted transition-colors hover:text-terminal-green">
                                {if is_spanish { "inicio ↑" } else { "top ↑" }}
                            </a>
                        </div>
                    </div>
                </aside>

                <button
                    type="button"
                    class="fixed bottom-5 right-5 z-40 inline-flex min-h-11 items-center gap-3 rounded-md border border-terminal-border bg-terminal-surface px-4 py-2.5 font-jetbrains text-sm font-semibold text-terminal-green shadow-lg transition-colors hover:bg-terminal-elevated focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-terminal-cyan lg:hidden"
                    aria-controls="article-table-of-contents-sheet"
                    aria-expanded=move || if is_mobile_table_of_contents_open.get() { "true" } else { "false" }
                    on:click=move |_| set_is_mobile_table_of_contents_open.set(true)
                >
                    <span>{if is_spanish { "Secciones" } else { "Sections" }}</span>
                    <span class="inline-flex min-h-6 min-w-6 items-center justify-center rounded border border-terminal-border bg-terminal-bg px-1.5 font-jetbrains text-xs text-terminal-muted">{total_table_of_contents_items}</span>
                </button>

                <div
                    class="fixed inset-0 z-40 bg-terminal-text/40 backdrop-blur-sm lg:hidden"
                    class:hidden=move || !is_mobile_table_of_contents_open.get()
                    on:click=move |_| set_is_mobile_table_of_contents_open.set(false)
                ></div>
                <div
                    class="fixed inset-x-0 bottom-0 z-50 max-h-[78vh] overflow-y-auto rounded-t-xl border border-terminal-border bg-terminal-bg px-5 pt-5 pb-6 shadow-2xl lg:hidden"
                    class:hidden=move || !is_mobile_table_of_contents_open.get()
                    id="article-table-of-contents-sheet"
                    data-article-table-of-contents-sheet="true"
                    role="dialog"
                    aria-modal="true"
                    aria-label="Article table of contents"
                >
                    <div class="flex items-start justify-between gap-4">
                        <div>
                            <p class="font-jetbrains text-xs font-semibold text-terminal-green">
                                <span class="text-terminal-amber">"$"</span>
                                {if is_spanish { " cat ./contenido.md" } else { " cat ./toc.md" }}
                            </p>
                            <p class="mt-2 font-instrument text-xl leading-tight font-bold text-terminal-text">
                                {if is_spanish { "Ir a una sección" } else { "Jump to a section" }}
                            </p>
                        </div>
                        <button
                            type="button"
                            class="min-h-11 rounded-md border border-terminal-border bg-terminal-surface px-3 py-2 text-sm font-medium text-terminal-muted transition-colors hover:bg-terminal-elevated hover:text-terminal-text focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-terminal-cyan"
                            on:click=move |_| set_is_mobile_table_of_contents_open.set(false)
                        >
                            {if is_spanish { "Cerrar" } else { "Close" }}
                        </button>
                    </div>

                    <nav aria-label="Article table of contents" class="mt-4 flex max-h-[58vh] flex-col gap-1.5 overflow-y-auto pr-1 pb-2">
                        {mobile_table_of_contents_items
                            .into_iter()
                            .enumerate()
                            .map(|(index, item)| {
                                let level = display_level(item.level, first_level);
                                let item_index = index.to_string();
                                let title = item.title;
                                let is_disabled = item.id.is_none();
                                let level_class = match level {
                                    1 => "px-2",
                                    2 => "pl-5 pr-2",
                                    _ => "pl-8 pr-2",
                                };
                                let class = format!(
                                    "article-table-of-contents-item flex items-start rounded py-1 {level_class} text-xs leading-normal transition-colors hover:bg-terminal-elevated hover:text-terminal-text{}",
                                    if is_disabled { " is-disabled" } else { "" }
                                );

                                match item.id {
                                    Some(id) => {
                                        let href = format!("#{id}");

                                        Either::Left(view! {
                                            <a
                                                href=href
                                                class=class
                                                data-article-table-of-contents-index=item_index
                                                on:click=move |_| set_is_mobile_table_of_contents_open.set(false)
                                            >
                                                <span aria-hidden="true" class="mr-1 shrink-0 text-terminal-amber" class:hidden=level == 1>"↳"</span>
                                                <span class="article-table-of-contents-label min-w-0 flex-1">{title}</span>
                                            </a>
                                        })
                                    }
                                    None => Either::Right(view! {
                                        <span class=class data-article-table-of-contents-index=item_index aria-disabled="true">
                                            <span aria-hidden="true" class="mr-1 shrink-0 text-terminal-amber" class:hidden=level == 1>"↳"</span>
                                            <span class="article-table-of-contents-label min-w-0 flex-1">{title}</span>
                                        </span>
                                    }),
                                }
                            })
                            .collect_view()}
                    </nav>
                </div>
            </>
        })
    }
}

fn display_level(level: u8, first_level: u8) -> u8 {
    level.saturating_sub(first_level).saturating_add(1)
}

#[cfg(test)]
mod tests {
    use super::display_level;

    #[test]
    fn toc_levels_are_relative_to_the_first_heading() {
        assert_eq!(display_level(2, 2), 1);
        assert_eq!(display_level(3, 2), 2);
        assert_eq!(display_level(2, 1), 2);
    }
}
