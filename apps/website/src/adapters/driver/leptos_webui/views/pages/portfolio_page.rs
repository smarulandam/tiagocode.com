use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use crate::adapters::driver::leptos_webui::controllers::portfolio_detail_controller;
use crate::adapters::driver::leptos_webui::views::components::common::SeoMetaTags;
use crate::adapters::driver::leptos_webui::views::components::common::UnexpectedError;
use crate::adapters::driver::leptos_webui::views::components::portfolio::PortfolioSectionRenderer;
use crate::application::domain::layout::MenuTree;

#[component]
pub fn PortfolioPage() -> impl IntoView {
    let language = use_params_map()
        .get_untracked()
        .get("lang")
        .unwrap_or("en".into());

    let page_data = OnceResource::new(portfolio_detail_controller(
        language.clone(),
        format!("/{language}"),
    ));
    let social_menu = use_context::<RwSignal<Option<MenuTree>>>();

    view! {
        <Suspense fallback=move || {
            view! { <div class="bg-smoke"></div> }
        }>
            {move || {
                page_data
                    .get()
                    .map(|data| {
                        if data.is_err() {
                            return view! { <UnexpectedError /> }.into_any();
                        }
                        let portfolio = data.unwrap();

                        view! {
                            <SeoMetaTags metatags=portfolio.metatags().clone() />
                            <PortfolioSectionRenderer
                                sections=portfolio.sections().clone()
                                social_menu=social_menu.as_ref().and_then(|menu| menu.get())
                            />
                        }.into_any()
                    })
            }}
        </Suspense>
    }
}
