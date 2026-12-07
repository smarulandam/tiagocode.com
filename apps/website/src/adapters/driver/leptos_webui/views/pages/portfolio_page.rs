use crate::adapters::driver::leptos_webui::controllers::portfolio_detail_controller;
use crate::adapters::driver::leptos_webui::views::components::common::{
    PageLoadingSkeleton, SeoMetaTags, UnexpectedError,
};
use crate::adapters::driver::leptos_webui::views::components::portfolio::PortfolioSectionRenderer;
use crate::application::domain::layout::MenuTree;
use crate::i18n::Locale;
use leptos::prelude::*;

#[component]
pub fn PortfolioPage() -> impl IntoView {
    let locale = use_context::<Locale>().expect("locale must be provided by SiteLayout");

    let page_data = OnceResource::new(portfolio_detail_controller(locale));
    let social_menu = use_context::<RwSignal<Option<MenuTree>>>();

    view! {
        <Suspense fallback=PageLoadingSkeleton>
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
