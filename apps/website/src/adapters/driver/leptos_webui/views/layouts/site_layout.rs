use leptos::either::Either;
use leptos::prelude::*;
use leptos_router::components::Outlet;
use leptos_router::hooks::{use_location, use_params_map};

use crate::adapters::driver::leptos_webui::controllers::layout_controller;
use crate::adapters::driver::leptos_webui::views::components::common::{
    Navbar, SiteFooter, TerminalNavbar,
};
use crate::application::domain::layout::MenuTree;

#[component]
pub fn SiteLayout() -> impl IntoView {
    let language = use_params_map()
        .get_untracked()
        .get("lang")
        .unwrap_or("en".into());
    let layout = OnceResource::new(layout_controller(language));
    let footer_layout = layout.clone();
    let location = use_location();
    let is_homepage =
        Memo::new(move |_| matches!(location.pathname.get().as_str(), "/" | "/en" | "/es"));
    let is_articles_page = Memo::new(move |_| {
        let path = location.pathname.get();
        path == "/articles"
            || path.starts_with("/articles/")
            || path == "/es/articulos"
            || path.starts_with("/es/articulos/")
    });
    let main_menu_context = RwSignal::new(None::<MenuTree>);
    let social_menu_context = RwSignal::new(None::<MenuTree>);
    provide_context(main_menu_context);
    provide_context(social_menu_context);

    view! {
        <div class="flex min-h-screen flex-col">
        <Transition fallback=move || { view! { <div class="flex flex-wrap items-center justify-between max-w-[1320px] mx-auto py-4 px-5 xl:px-0"></div> }}>
            <header
                class=move || {
                    if is_homepage.get() || is_articles_page.get() {
                        "site-header static top-0 start-0 z-20 w-full border-b border-terminal-border bg-terminal-surface shadow-none transition duration-[160ms] ease-out hover:shadow-none"
                    } else {
                        "site-header fixed top-0 start-0 z-20 w-full border-b border-gray-200 bg-white shadow-smoke-shadow transition duration-[160ms] ease-out hover:shadow-smoke-shadow-hover"
                    }
                }
                id="header"
            >
                {move || {
                    layout
                    .get()
                    .map(|data| {
                        match data {
                            Err(_) => Either::Left(view! { <span></span> }),
                            Ok(data) => {
                                main_menu_context.set(Some(data.main_menu().clone()));
                                social_menu_context.set(Some(data.social_menu().clone()));
                                Either::Right(if is_homepage.get() || is_articles_page.get() {
                                    view! {
                                        <TerminalNavbar
                                            main_menu=data.main_menu().clone()
                                            active_page=if is_homepage.get() { "home" } else { "blog" }
                                        />
                                    }
                                    .into_any()
                                } else {
                                    view! {
                                        <Navbar
                                            main_menu=data.main_menu().clone()
                                            social_menu=data.social_menu().clone()
                                        />
                                    }
                                    .into_any()
                                })
                            },
                        }
                    })
                }}
            </header>
        </Transition>
        <main class=move || if is_homepage.get() || is_articles_page.get() {
            "flex-[1_0_auto] bg-terminal-bg text-terminal-text"
        } else {
            "site-main flex-[1_0_auto] bg-smoke"
        }>
            <div class=move || {
                if is_homepage.get() {
                    "mx-0 min-h-0 w-full max-w-none px-0 py-8 max-md:py-5"
                } else if is_articles_page.get() {
                    "container mx-auto max-w-6xl px-6 py-8 max-md:px-4 max-md:py-5"
                } else {
                    "site-container container mx-auto max-w-[1320px] px-5 pt-[110px] xl:px-0 lg:pt-[128px]"
                }
            }>
                <Outlet/>
            </div>
        </main>
        <Transition fallback=|| view! { <span></span> }>
            {move || {
                footer_layout.get().map(|result| match result {
                    Ok(data) => {
                        let mut footer_items = data.main_menu().items().clone();
                        for item in data.social_menu().items() {
                            if !footer_items.iter().any(|existing| existing.url().to_string() == item.url().to_string()) {
                                footer_items.push(item.clone());
                            }
                        }
                        Either::Left(view! { <SiteFooter items=footer_items /> })
                    }
                    Err(_) => Either::Right(view! { <span></span> }),
                })
            }}
        </Transition>
        </div>
    }
}
