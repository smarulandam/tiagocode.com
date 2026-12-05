use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use super::ArticleCard;
use crate::adapters::driver::leptos_webui::views::components::common::Pill;
use crate::application::domain::article::{Article, Category};
use crate::application::domain::page::Page;
use crate::t;

#[component]
pub fn ArticleListSection(page: Page, categories: Vec<Category>, articles: Vec<Article>) -> impl IntoView {
    let route_params = use_params_map().get_untracked();
    let active_category = route_params.get("category");
    let has_active_category = active_category.is_some();
    let are_articles_empty = articles.is_empty();
    let article_total = articles.len();
    let counts_label = format!(
        "{article_total} {} · {} {}",
        t!("articles:article_plural"),
        categories.len(),
        t!("articles:topic_plural"),
    );

    view! {
        <div class="flex flex-col gap-6 font-jetbrains max-md:gap-5">
            <section class="flex flex-col gap-3 rounded-lg border border-terminal-border bg-terminal-surface p-4 max-md:gap-[0.65rem] max-md:p-[0.875rem]" aria-label=t!("articles:section_aria_label")>
                <div class="flex items-start justify-between gap-4 max-md:gap-2">
                    <div class="flex min-w-0 flex-1 flex-col gap-1">
                        <p class="m-0 font-jetbrains text-xs font-semibold text-terminal-green">
                            <span class="text-terminal-amber">"$"</span> {t!("articles:command")}
                        </p>
                        <h1 class="m-0 font-instrument text-2xl font-bold leading-[1.2] tracking-[-0.02em] text-terminal-text max-md:text-xl">
                            {page.title().to_string()}
                        </h1> 
                        <p class="m-0 font-instrument text-base leading-[1.5] text-terminal-muted [text-wrap:pretty]">
                            {t!("articles:description")}
                        </p>
                    </div>
                    <span class="flex-none whitespace-nowrap rounded-full bg-terminal-green-dim px-[0.55rem] py-[0.2rem] text-xs tabular-nums text-terminal-green max-md:hidden">
                        {counts_label}
                    </span>
                    <span class="hidden flex-none whitespace-nowrap rounded-full bg-terminal-green-dim px-[0.55rem] py-[0.2rem] text-xs tabular-nums text-terminal-green max-md:inline-flex">
                        {t!("articles:mobile_count", count = article_total)}
                    </span>
                </div>
                <div
                    class="flex flex-wrap items-center gap-[0.4rem] border-t border-terminal-border pt-3"
                    role="group"
                    aria-label=t!("articles:filter_aria_label")
                >
                    <Pill
                        link=t!("articles:articles_link").to_string()
                        text=t!("articles:all_categories_link").to_string()
                        terminal_filter=true
                        terminal_filter_active=!has_active_category
                        class=if !has_active_category { "before:mr-[0.3rem] before:content-['*']" } else { "" }
                    />
                    {categories.into_iter().map(|category| {
                        let href = category.slug().to_string();
                        let slug = href.rsplit('/').next().unwrap_or_default();
                        let is_active = active_category.as_deref() == Some(slug);
                        view! {
                            <Pill
                                link=href
                                text=category.title().to_string()
                                emoji=category.emoji().to_string()
                                terminal_filter=true
                                terminal_filter_active=is_active
                                class=if is_active { "before:mr-[0.3rem] before:content-['*']" } else { "" }
                            />
                        }
                    }).collect_view()}
                </div>
            </section>
            <section class="overflow-hidden rounded-lg border border-terminal-border bg-terminal-surface" aria-label=t!("articles:list_aria_label")>
                <Show
                    when=move || !are_articles_empty
                    fallback=move || view! {
                        <div class="flex flex-col items-center gap-2 px-6 py-10 text-center">
                            <p class="m-0 text-sm text-terminal-amber">{t!("articles:empty_count")}</p>
                            <span class="font-instrument text-base leading-[1.5] text-terminal-muted">{t!("articles:empty_description")}</span>
                        </div>
                    }
                >
                    {articles.clone().into_iter().map(|article| view! {
                        <ArticleCard
                            date=article.created_at().to_string_with_format("%b %d, %Y")
                            title=article.title().to_string()
                            summary=article.summary().to_string()
                            slug=article.slug().to_string()
                            category=article.category().clone()
                            thumbnail=article.thumbnail().clone()
                            read_label=t!("articles:read_article_link").to_string()
                        />
                    }).collect_view()}
                </Show>
            </section>
        </div>
    }
}
