use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use crate::adapters::driver::leptos_webui::controllers::articles_list_controller;
use crate::adapters::driver::leptos_webui::views::components::blog::ArticleListSection;
use crate::adapters::driver::leptos_webui::views::components::common::{
    SeoMetaTags, UnexpectedError,
};

#[component]
pub fn BlogListPage() -> impl IntoView {
    let route_params = use_params_map();

    let page_data = Resource::new(
        move || {
            let route_params = route_params.get();
            (
                route_params.get("lang").unwrap_or("en".into()),
                route_params.get("page").unwrap_or("articles".into()),
                route_params.get("category"),
            )
        },
        |(language, slug, category)| {
            articles_list_controller(language, format!("/{slug}"), category)
        },
    );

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
