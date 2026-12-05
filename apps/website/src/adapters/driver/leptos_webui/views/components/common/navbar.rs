use leptos::prelude::*;
use leptos_router::components::A;

use super::language_switcher::LanguageSwitcher;

use crate::adapters::driver::leptos_webui::views::components::common::Logo;
use crate::adapters::driver::leptos_webui::views::components::common::NavigationMenu;
use crate::application::domain::layout::MenuTree;

#[component]
pub fn TerminalNavbar(main_menu: MenuTree, active_page: &'static str) -> impl IntoView {
    let menu_items = main_menu.items();
    let home_url = menu_items
        .first()
        .map(|item| item.url().to_string())
        .unwrap_or_else(|| "/".to_string());
    let page_path = if active_page == "blog" {
        "~/articles"
    } else {
        "~"
    };

    view! {
        <nav class="w-full border-0 bg-terminal-surface" aria-label="Primary navigation">
            <div class="mx-auto flex min-h-[3.75rem] w-full max-w-6xl items-center justify-between gap-4 px-6 py-3 max-md:flex-wrap max-md:justify-between max-md:gap-x-3 max-md:gap-y-[0.55rem] max-md:px-4">
                <A href=home_url attr:class="whitespace-nowrap font-jetbrains text-sm font-semibold leading-[1.4] text-terminal-text">
                    <span class="text-terminal-green">">"</span>
                    " Santiago Marulanda "
                    <span class="font-normal text-terminal-muted">{page_path}</span>
                </A>
                <div class="flex items-center gap-[0.35rem] max-md:w-full max-md:justify-between max-md:gap-[0.15rem]">
                    <ul class="m-0 flex list-none items-center gap-[0.3rem] p-0 max-md:flex-wrap max-md:gap-[0.05rem]" aria-label="Site sections">
                        // Keep Drupal's destinations; only map their ordered labels to the terminal design.
                        {menu_items.iter().enumerate().take(2).map(|(index, item)| {
                            let href = item.url().to_string();
                            let label = if index == 0 { "./home" } else { "./blog" };
                            let is_active = (index == 0 && active_page == "home")
                                || (index == 1 && active_page == "blog");
                            let target = if href.starts_with("mailto:") || !item.url().is_absolute() { "_self" } else { "_blank" };
                            view! {
                                <li>
                                    <a class="inline-flex min-h-8 items-center whitespace-nowrap rounded border border-transparent px-[0.65rem] py-[0.35rem] font-jetbrains text-xs font-medium leading-[1.2] text-terminal-muted transition-[color,background-color,border-color] duration-[140ms] hover:border-terminal-border hover:bg-terminal-elevated hover:text-terminal-green aria-[current=page]:border-terminal-border aria-[current=page]:bg-terminal-elevated aria-[current=page]:text-terminal-green max-md:min-h-[1.8rem] max-md:px-[0.4rem]" href=href target=target rel="noopener noreferrer" aria-current=if is_active { Some("page") } else { None }>
                                        {label}
                                    </a>
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                    {menu_items.iter().enumerate().skip(2).map(|(index, item)| {
                        let href = item.url().to_string();
                        let label = if index == 2 { "contact_me".to_string() } else { item.title().to_string() };
                        let target = if href.starts_with("mailto:") || !item.url().is_absolute() { "_self" } else { "_blank" };
                        view! { <a class="inline-flex min-h-8 items-center whitespace-nowrap rounded border border-terminal-green/30 bg-terminal-green-dim px-[0.65rem] py-[0.35rem] font-jetbrains text-xs font-medium leading-[1.2] text-terminal-green transition-[color,background-color,border-color] duration-[140ms] hover:bg-terminal-green hover:text-terminal-bg max-md:min-h-[1.8rem] max-md:px-[0.4rem]" href=href target=target rel="noopener noreferrer">{label}</a> }
                    }).collect_view()}
                    {if menu_items.len() < 3 {
                        view! { <a href="#connect" class="inline-flex min-h-8 items-center whitespace-nowrap rounded border border-terminal-green/30 bg-terminal-green-dim px-[0.65rem] py-[0.35rem] font-jetbrains text-xs font-medium leading-[1.2] text-terminal-green transition-[color,background-color,border-color] duration-[140ms] hover:bg-terminal-green hover:text-terminal-bg max-md:min-h-[1.8rem] max-md:px-[0.4rem]">"contact_me"</a> }.into_any()
                    } else {
                        view! {}.into_any()
                    }}
                    <div class="flex items-center gap-2">
                        <LanguageSwitcher />
                    </div>
                </div>
            </div>
        </nav>
    }
}

#[component]
pub fn Navbar(main_menu: MenuTree, social_menu: MenuTree) -> impl IntoView {
    let (open_mobile_menu, set_open_mobile_menu) = signal(false);

    view! {
        <nav>
            <div class="flex flex-wrap items-center justify-between max-w-[1320px] mx-auto py-4 px-5 xl:px-0">
                <Logo />
                <div class="flex items-center gap-1.5 md:gap-2">
                    <div class="order-1 md:order-3">
                        <NavigationMenu
                            items=social_menu.items().clone()
                            item_class="block py-0 px-2 md:px-3"
                            container_class="flex items-center font-medium"
                        />
                    </div>
                    <div class="hidden md:block md:order-1">
                        <NavigationMenu
                            items=main_menu.items().clone()
                            item_class="block py-0 px-3 uppercase"
                            container_class="flex items-center font-medium"
                        />
                    </div>
                    <div class="order-2">
                        <LanguageSwitcher />
                    </div>
                </div>
                <div class="order-3 block md:hidden">
                    <button
                        type="button"
                        class="inline-flex items-center justify-center w-10 h-10 rounded-lg bg-white p-2 text-sm text-gray-500 hover:bg-gray-100 focus:outline-hidden focus:ring-2 focus:ring-gray-200"
                        aria-controls="mobile-menu"
                        aria-expanded=move || open_mobile_menu.get().to_string()
                        on:click=move |_| set_open_mobile_menu.update(|v| *v = !*v)
                    >
                        <span class="sr-only">Open main menu</span>
                        <svg
                            class="w-5 h-5"
                            aria-hidden="true"
                            xmlns="http://www.w3.org/2000/svg"
                            fill="none"
                            viewBox="0 0 17 14"
                        >
                            <path
                                stroke="currentColor"
                                stroke-linecap="round"
                                stroke-linejoin="round"
                                stroke-width="2"
                                d="M1 1h15M1 7h15M1 13h15"
                            />
                        </svg>
                    </button>
                </div>
                <div
                    id="mobile-menu"
                    class="order-4 w-full md:hidden md:w-auto"
                    class:hidden=move || !open_mobile_menu.get()
                >
                    <NavigationMenu
                        items=main_menu.items().clone()
                        anchor_class="block"
                        item_class="block py-2 px-3 text-gray-900 rounded-xs hover:bg-gray-100 md:hover:bg-transparent md:border-0 md:p-0 uppercase"
                        container_class="font-medium flex flex-col gap-2 p-4 md:p-0 mt-4 border border-gray-100 rounded-lg bg-gray-50 md:flex-row md:gap-8 md:mt-0 md:border-0 md:bg-white"
                    />
                </div>
            </div>
        </nav>
    }
}
