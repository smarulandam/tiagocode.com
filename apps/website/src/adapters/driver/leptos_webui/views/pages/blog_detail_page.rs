use leptos::prelude::*;
use leptos_meta::{Script, Stylesheet};
use leptos_router::components::A;
use leptos_router::hooks::{use_location, use_params_map};

use crate::adapters::driver::leptos_webui::controllers::article_detail_controller;
use crate::adapters::driver::leptos_webui::views::components::blog::ArticleContentRenderer;
use crate::adapters::driver::leptos_webui::views::components::blog::ArticleContentTable;
use crate::adapters::driver::leptos_webui::views::components::blog::ArticleHeader;
use crate::adapters::driver::leptos_webui::views::components::common::UnexpectedError;
use crate::adapters::driver::leptos_webui::views::components::common::{ImageView, SeoMetaTags};
use crate::application::domain::article::Article;
use crate::t;

#[component]
pub fn BlogDetailPage() -> impl IntoView {
    let language = use_params_map()
        .get_untracked()
        .get("lang")
        .unwrap_or("en".into());
    let slug = use_location().pathname.read_untracked().to_string();

    let page_data = OnceResource::new(article_detail_controller(language.clone(), slug));

    view! {
        <Suspense fallback=move || { view! { <div>{t!("article_detail:loading")}</div> } }>
            {move || {
                page_data
                .get()
                .map(|data| {
                    if data.is_err() {
                        return view! { <UnexpectedError /> }.into_any();
                    }

                    let article: Article = data.unwrap();
                    let table_of_contents_items = article.content_table().clone();
                    let articles_path = t!("articles:articles_link").to_string();

                    view! {
                        <SeoMetaTags metatags=article.metatags().clone() />
                        <Stylesheet href="/assets/plugins/prismjs/prism-tomorrow.min.css" />
                        <Stylesheet href="/assets/plugins/prismjs/prism-toolbar.min.css" />
                        {article.has_slider().then(|| {
                            view! {
                                <Stylesheet href="/assets/plugins/splidejs/css/splide.min.css" />
                                <Script src="/assets/plugins/splidejs/js/splide.min.js" />
                            }
                        })}
                        <div id="top" class="article-shell w-full py-6 md:py-8">
                            <div class="mb-5 flex items-center justify-between gap-4 font-jetbrains text-xs text-terminal-muted md:mb-6">
                                <A href=articles_path.clone() attr:class="text-terminal-cyan transition-colors hover:text-terminal-green">
                                    {t!("article_detail:back_to_articles_link")}
                                </A>
                                <span class="shrink-0 tabular-nums">
                                    {t!("article_detail:reading_time", minutes = article.estimated_reading_time())}
                                </span>
                            </div>
                            <div class="grid grid-cols-1 items-start gap-6 lg:grid-cols-12 lg:gap-8">
                                <article class="min-w-0 lg:col-span-8">
                                    <ArticleHeader article=article.clone() />
                                    <figure class="mt-6 overflow-hidden rounded-lg border border-terminal-border bg-terminal-surface">
                                        <ImageView
                                            image=article.thumbnail().clone()
                                            class="aspect-video w-full object-cover"
                                            with_wrapper=false
                                            loading=Some("eager")
                                            decoding=Some("async")
                                        />
                                        <figcaption class="flex items-center justify-between gap-3 border-t border-terminal-border px-4 py-3 font-jetbrains text-xs text-terminal-muted">
                                            <span class="truncate">{article.thumbnail().alt().to_string()}</span>
                                            <span class="shrink-0 text-terminal-cyan">"[16:9]"</span>
                                        </figcaption>
                                    </figure>
                                    <ArticleContentRenderer content=article.content().clone() />
                                </article>
                                <div class="min-w-0 lg:sticky lg:top-6 lg:col-span-4 lg:self-start">
                                    <ArticleContentTable
                                        items=table_of_contents_items
                                        articles_path=articles_path
                                    />
                                </div>
                            </div>
                        </div>
                        <Script src="/assets/js/article-detail.js" defer="true" />
                    }.into_any()
                })
            }}
        </Suspense>
    }
}
