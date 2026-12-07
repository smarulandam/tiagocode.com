use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use crate::adapters::driver::leptos_webui::controllers::articles_list_controller;
use crate::adapters::driver::leptos_webui::views::components::blog::ArticleListSection;
use crate::adapters::driver::leptos_webui::views::components::common::{
    PageLoadingSkeleton, SeoMetaTags, UnexpectedError,
};
use crate::i18n::Locale;

#[component]
pub fn BlogListPage() -> impl IntoView {
    let route_params = use_params_map();
    let locale = use_context::<Locale>().expect("locale must be provided by SiteLayout");

    let page_data = Resource::new(
        move || route_params.get().get("category"),
        move |category| articles_list_controller(locale, category),
    );

    view! {
        <Suspense fallback=|| view! { <PageLoadingSkeleton/> }>
            {move || {
                page_data
                    .get()
                    .map(|data| {
                        if data.is_err() {
                            return view! { <UnexpectedError /> }.into_any();
                        }
                        let (page, categories, articles) = data.unwrap();
                        view! {
                            <SeoMetaTags metatags=page.metatags().clone() />
                            <div class="articles-page">
                                <ArticleListSection page=page.clone() articles=articles categories=categories />
                            </div>
                        }.into_any()
                    })
            }}
        </Suspense>
    }
}
