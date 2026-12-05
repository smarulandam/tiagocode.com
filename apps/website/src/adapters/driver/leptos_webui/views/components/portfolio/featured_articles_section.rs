use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;

use crate::adapters::driver::leptos_webui::views::components::common::ImageView;
use crate::application::domain::article::Article;

#[component]
pub fn FeaturedArticlesSection(
    title: String,
    text: String,
    articles: Vec<Article>,
) -> impl IntoView {
    let language = use_params_map()
        .get_untracked()
        .get("lang")
        .unwrap_or_else(|| "en".into());
    let articles_link = if language == "es" {
        "/es/articulos"
    } else {
        "/articles"
    };
    let article_cta = if language == "es" {
        "Leer →"
    } else {
        "Read →"
    };
    let visible_article_count = articles.len().min(2);

    view! {
        <section id="blog" class="flex min-w-0 flex-col gap-4">
            <header class="flex flex-col gap-[0.4rem]">
                <p class="m-0 font-jetbrains text-xs font-semibold leading-[1.5] text-terminal-green" aria-hidden="true">
                    <span class="text-terminal-amber">"$"</span> " ls -la ./tech-blog"
                </p>
                <h2 class="m-0 text-2xl font-bold leading-[1.25] tracking-[-0.025em] text-terminal-text">{title}</h2>
                <p class="m-0 text-base leading-[1.65] text-terminal-muted [text-wrap:pretty]">{text}</p>
            </header>

            <div class="divide-y divide-terminal-border overflow-hidden rounded-lg border border-terminal-border bg-terminal-surface">
                {articles.into_iter().take(2).map(|article| {
                    let link = article.slug().to_string();
                    let date = article.created_at().to_string_with_format("%b %d, %Y");
                    let category = format!("{} {}", article.category().title().to_string(), article.category().emoji().to_string());
                    let title = article.title().to_string();
                    let summary = article.summary().to_string();
                    view! {
                        <A href=link attr:class="group flex items-center gap-4 px-5 py-4 text-inherit no-underline transition-colors duration-[140ms] hover:bg-terminal-elevated max-md:flex-wrap max-md:gap-3 max-md:p-[0.875rem] max-compact:grid max-compact:grid-cols-[6rem_minmax(0,1fr)]">
                            <ImageView
                                image=article.thumbnail().clone()
                                with_wrapper=false
                                class="h-28 w-44 flex-[0_0_11rem] rounded-md border border-terminal-border object-cover max-md:h-16 max-md:w-24 max-md:flex-[0_0_6rem] max-compact:row-span-2"
                                loading=Some("lazy")
                                decoding=Some("async")
                            />
                            <div class="flex min-w-0 flex-1 flex-col gap-[0.3rem] max-md:basis-[calc(100%-8.5rem)] max-compact:col-start-2">
                                <div class="flex flex-wrap items-center gap-x-3 gap-y-[0.4rem] font-jetbrains text-xs leading-[1.4] text-terminal-muted">
                                    <time class="text-terminal-cyan">{date}</time>
                                    <span class="text-terminal-amber">{format!("[{category}]")}</span>
                                </div>
                                <h3 class="m-0 text-base font-semibold leading-[1.3] text-terminal-text group-hover:text-terminal-green max-md:text-sm">{title}</h3>
                                <p class="m-0 text-sm leading-[1.5] text-terminal-muted">{summary}</p>
                            </div>
                            <span class="ml-auto flex-none font-jetbrains text-xs leading-[1.4] text-terminal-muted max-compact:col-start-2 max-compact:ml-0" aria-hidden="true">{article_cta}</span>
                        </A>
                    }
                }).collect_view()}
            </div>

            <div class="flex items-center justify-between gap-3 font-jetbrains text-xs leading-[1.5] text-terminal-muted">
                <span>{if language == "es" { format!("total {visible_article_count} artículos") } else { format!("total {visible_article_count} posts") }}</span>
                <A href=articles_link attr:class="text-terminal-cyan no-underline hover:underline">{if language == "es" { "Ver todos los artículos →" } else { "View all articles →" }}</A>
            </div>
        </section>
    }
}
