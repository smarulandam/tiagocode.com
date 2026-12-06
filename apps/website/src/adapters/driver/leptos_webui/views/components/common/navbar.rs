use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_location;

use super::language_switcher::LanguageSwitcher;
use crate::application::domain::layout::MenuTree;
use crate::t;

#[component]
pub fn TerminalNavbar(
    main_menu: MenuTree,
    is_routing: RwSignal<bool>,
    page_path: String,
) -> impl IntoView {
    let menu_items = main_menu.items();
    let pathname = use_location().pathname;
    let home_url = menu_items
        .first()
        .map(|item| item.url().to_string())
        .unwrap_or_else(|| "/".to_string());

    view! {
        <nav class="w-full border-0 bg-terminal-surface" aria-label=t!("home:primary_navigation")>
            <div class="flex gap-4 justify-between items-center py-3 px-6 mx-auto w-full max-w-6xl min-h-[3.75rem] max-md:flex-wrap max-md:justify-between max-md:gap-x-3 max-md:gap-y-[0.55rem] max-md:px-4">
                <A
                    href=home_url
                    attr:class="whitespace-nowrap font-jetbrains text-sm font-semibold leading-[1.4] text-terminal-text"
                >
                    <span class="text-terminal-green">">"</span>
                    " Santiago Marulanda "
                    <span class="font-normal text-terminal-muted">{page_path}</span>
                </A>
                <span
                    class=move || {
                        if is_routing.get() {
                            "inline-flex shrink-0 items-center gap-1.5 rounded bg-terminal-green-dim px-2 py-1 font-jetbrains text-[11px] font-medium text-terminal-green"
                        } else {
                            "hidden"
                        }
                    }
                    role="status"
                    aria-live="polite"
                    aria-label=t!("article_detail:loading")
                >
                    <span
                        class="inline-block w-3 h-3 rounded-full border-2 route-loading-spinner border-terminal-green/30 border-t-terminal-green"
                        aria-hidden="true"
                    ></span>
                    <span class="hidden sm:inline-block max-w-[32ch] truncate max-md:hidden">
                        {move || format!("cd /{}", pathname.get().trim_start_matches('/'))}
                    </span>
                </span>
                <div class="flex items-center gap-[0.35rem] max-md:w-full max-md:justify-between max-md:gap-[0.15rem]">
                    <ul
                        class="flex items-center p-0 m-0 list-none gap-[0.3rem] max-md:flex-wrap max-md:gap-[0.05rem]"
                        aria-label=t!("home:site_sections")
                    >
                        {menu_items
                            .iter()
                            .map(|item| {
                                let href = item.url().to_string();
                                let label = format!("./{}", item.menu_label());
                                let is_internal = !item.url().is_mailto() && !item.url().is_absolute();
                                let target = if item.url().is_mailto() || is_internal { "_self" } else { "_blank" };
                                let class = "inline-flex items-center text-xs font-medium whitespace-nowrap rounded border border-transparent min-h-8 px-[0.65rem] py-[0.35rem] font-jetbrains leading-[1.2] text-terminal-muted transition-[color,background-color,border-color] duration-[140ms] max-md:min-h-[1.8rem] max-md:px-[0.4rem] hover:border-terminal-border hover:bg-terminal-elevated hover:text-terminal-green";
                                view! {
                                    <li>
                                        {if is_internal {
                                            view! {
                                                <A attr:class=class href=href>
                                                    {label}
                                                </A>
                                            }
                                                .into_any()
                                        } else {
                                            view! {
                                                <a class=class href=href target=target rel="noopener noreferrer">
                                                    {label}
                                                </a>
                                            }
                                                .into_any()
                                        }}
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                    <div class="flex gap-2 items-center">
                        <LanguageSwitcher />
                    </div>
                </div>
            </div>
        </nav>
    }
}
