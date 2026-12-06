use leptos::either::Either;
use leptos::prelude::*;
use leptos_router::components::Outlet;
use leptos_router::hooks::{use_location, use_params_map};

use crate::adapters::driver::leptos_webui::controllers::layout_controller;
use crate::adapters::driver::leptos_webui::views::components::common::{
    PageLoadingSkeleton, SiteFooter, TerminalNavbar,
};
use crate::application::domain::layout::MenuTree;
use crate::t;

#[component]
pub fn SiteLayout() -> impl IntoView {
    let language = use_params_map()
        .get_untracked()
        .get("lang")
        .unwrap_or("en".into());
    let layout = OnceResource::new(layout_controller(language.clone()));
    let location = use_location();
    let is_routing =
        use_context::<RwSignal<bool>>().expect("routing state must be provided by App");
    let is_homepage =
        Memo::new(move |_| matches!(location.pathname.get().as_str(), "/" | "/en" | "/es"));
    let main_menu_context = RwSignal::new(None::<MenuTree>);
    let social_menu_context = RwSignal::new(None::<MenuTree>);

    provide_context(crate::i18n::Locale::from_code(&language));
    provide_context(main_menu_context);
    provide_context(social_menu_context);

    view! {
        <div class="flex min-h-screen flex-col">
            <Transition fallback=move || view! {
                <header
                    id="header"
                    class="site-header static top-0 start-0 z-20 w-full border-b border-terminal-border bg-terminal-surface shadow-none transition duration-[160ms] ease-out hover:shadow-none"
                >
                    <div class="mx-auto flex min-h-[3.75rem] w-full max-w-6xl items-center justify-between gap-4 px-6 py-3 max-md:flex-wrap max-md:justify-between max-md:gap-x-3 max-md:gap-y-[0.55rem] max-md:px-4"></div>
                </header>
            }>
                <header
                    id="header"
                    class="site-header relative top-0 start-0 z-20 w-full border-b border-terminal-border bg-terminal-surface shadow-none transition duration-[160ms] ease-out hover:shadow-none"
                >
                    <div
                        class=move || if is_routing.get() {
                            "absolute inset-x-0 top-0 z-10 h-[2.5px]"
                        } else {
                            "hidden"
                        }
                        aria-hidden="true"
                    >
                        <div class="mx-auto h-full w-full max-w-6xl overflow-hidden bg-terminal-border/40">
                            <div class="route-progress-bar h-full rounded-full bg-terminal-green"></div>
                        </div>
                    </div>
                    {move || {
                        layout
                        .get()
                        .map(|data| {
                            if data.is_err() {
                                return view! {<span></span>}.into_any();
                            }
                            let menus = data.unwrap();
                            main_menu_context.set(Some(menus.main_menu().clone()));
                            social_menu_context.set(Some(menus.social_menu().clone()));
                            view! {
                                <TerminalNavbar
                                    main_menu=menus.main_menu().clone()
                                    is_routing=is_routing
                                    page_path=if is_homepage.get() {
                                        "~".to_string()
                                    } else {
                                        format!("~/{}", t!("home:articles_dir"))
                                    }
                                />
                            }.into_any()
                        })
                    }}
                </header>
            </Transition>
            <main class="flex-[1_0_auto] bg-terminal-bg text-terminal-text">
                <div class="container mx-auto max-w-6xl px-6 py-8 max-md:px-4 max-md:py-5">
                    <div class=move || if is_routing.get() { "hidden" } else { "block" }>
                        <Outlet/>
                    </div>
                    <div class=move || if is_routing.get() { "block" } else { "hidden" }>
                        <PageLoadingSkeleton/>
                    </div>
                </div>
            </main>
            <Transition fallback=|| view! { <span></span> }>
                {move || {
                    layout.get().map(|result| match result {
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
