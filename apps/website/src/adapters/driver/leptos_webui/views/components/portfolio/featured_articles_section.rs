use leptos::prelude::*;
use leptos_router::components::A;

use crate::adapters::driver::leptos_webui::views::components::common::ImageView;
use crate::application::domain::article::Article;
use crate::t;

#[component]
pub fn FeaturedArticlesSection(
    title: String,
    text: String,
    articles: Vec<Article>,
) -> impl IntoView {
    let visible_article_count = articles.len().min(2);

    view! {
        <section id="blog" class="flex min-w-0 flex-col gap-4">
            <header class="flex flex-col gap-[0.4rem]">
                <p class="m-0 font-jetbrains text-xs font-semibold leading-[1.5] text-terminal-green" aria-hidden="true">
                    <span class="text-terminal-amber">"$"</span> {format!(" ls -la ./{}", t!("home:articles_file"))}
                </p>
                <h2 class="m-0 text-2xl font-bold leading-[1.25] tracking-[-0.025em] text-terminal-text">{title}</h2>
                <p class="m-0 text-base leading-[1.65] text-terminal-muted [text-wrap:pretty]">{text}</p>
            </header>

            <div class="divide-y divide-terminal-border overflow-hidden rounded-lg border border-terminal-border bg-terminal-surface">
                {articles.into_iter().take(2).map(|article| {
                    let link = article.slug().to_string();
                    let date = article.created_at().to_string_with_format("%b %d, %Y");
                    let category = format!("[{} {}]", article.category().title().as_str(), article.category().emoji().as_str());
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
                                    <span class="text-terminal-amber">{category}</span>
                                </div>
                                <h3 class="m-0 text-base font-semibold leading-[1.3] text-terminal-text group-hover:text-terminal-green max-md:text-sm">{title}</h3>
                                <p class="m-0 text-sm leading-[1.5] text-terminal-muted">{summary}</p>
                            </div>
                            <span class="ml-auto flex-none font-jetbrains text-xs leading-[1.4] text-terminal-muted max-compact:col-start-2 max-compact:ml-0" aria-hidden="true">{t!("home:read_article_link")}</span>
                        </A>
                    }
                }).collect_view()}
            </div>

            <div class="flex items-center justify-between gap-3 font-jetbrains text-xs leading-[1.5] text-terminal-muted">
                <span>{t!("home:featured_articles_total", count = visible_article_count)}</span>
                <A href=t!("articles:articles_link").to_string() attr:class="text-terminal-cyan no-underline hover:underline">{t!("home:view_all_articles_link")}</A>
            </div>
        </section>
    }
}
