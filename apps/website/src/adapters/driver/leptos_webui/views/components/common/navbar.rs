use leptos::prelude::*;
use leptos_router::components::A;

use super::language_switcher::LanguageSwitcher;
use voca_rs::manipulate::slugify;

use crate::application::domain::layout::MenuTree;
use crate::t;

#[component]
pub fn TerminalNavbar(main_menu: MenuTree, page_path: String) -> impl IntoView {
    let menu_items = main_menu.items();
    let home_url = menu_items
        .first()
        .map(|item| item.url().to_string())
        .unwrap_or_else(|| "/".to_string());

    view! {
        <nav class="w-full border-0 bg-terminal-surface" aria-label=t!("home:primary_navigation")>
            <div class="mx-auto flex min-h-[3.75rem] w-full max-w-6xl items-center justify-between gap-4 px-6 py-3 max-md:flex-wrap max-md:justify-between max-md:gap-x-3 max-md:gap-y-[0.55rem] max-md:px-4">
                <A href=home_url attr:class="whitespace-nowrap font-jetbrains text-sm font-semibold leading-[1.4] text-terminal-text">
                    <span class="text-terminal-green">">"</span>
                    " Santiago Marulanda "
                    <span class="font-normal text-terminal-muted">{page_path}</span>
                </A>
                <div class="flex items-center gap-[0.35rem] max-md:w-full max-md:justify-between max-md:gap-[0.15rem]">
                    <ul class="m-0 flex list-none items-center gap-[0.3rem] p-0 max-md:flex-wrap max-md:gap-[0.05rem]" aria-label=t!("home:site_sections")>
                        {menu_items.iter().take(2).map(|item| {
                            let href = item.url().to_string();
                            let label = format!("./{}", slugify(item.title()));
                            let target = if href.starts_with("mailto:") || !item.url().is_absolute() { "_self" } else { "_blank" };
                            view! {
                                <li>
                                    <a class="inline-flex min-h-8 items-center whitespace-nowrap rounded border border-transparent px-[0.65rem] py-[0.35rem] font-jetbrains text-xs font-medium leading-[1.2] text-terminal-muted transition-[color,background-color,border-color] duration-[140ms] hover:border-terminal-border hover:bg-terminal-elevated hover:text-terminal-green max-md:min-h-[1.8rem] max-md:px-[0.4rem]" href=href target=target rel="noopener noreferrer">
                                        {label}
                                    </a>
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                    {menu_items.iter().skip(2).map(|item| {
                        let href = item.url().to_string();
                        let label = format!("./{}", slugify(item.title()));
                        let target = if href.starts_with("mailto:") || !item.url().is_absolute() { "_self" } else { "_blank" };
                        view! {
                            <a class="inline-flex min-h-8 items-center whitespace-nowrap rounded border border-terminal-green/30 bg-terminal-green-dim px-[0.65rem] py-[0.35rem] font-jetbrains text-xs font-medium leading-[1.2] text-terminal-green transition-[color,background-color,border-color] duration-[140ms] hover:bg-terminal-green hover:text-terminal-bg max-md:min-h-[1.8rem] max-md:px-[0.4rem]" href=href target=target rel="noopener noreferrer">
                                {label}
                            </a>
                        }
                    }).collect_view()}
                    <div class="flex items-center gap-2">
                        <LanguageSwitcher />
                    </div>
                </div>
            </div>
        </nav>
    }
}
