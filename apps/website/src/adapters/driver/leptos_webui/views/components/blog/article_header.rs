use leptos::prelude::*;
use leptos_router::components::A;

use crate::application::domain::article::Article;

#[component]
pub fn ArticleHeader(article: Article, language: String) -> impl IntoView {
    let category_href = article.category().slug().to_string();
    let category_title = article.category().title().to_string();
    view! {
        <header class="flex flex-col gap-4 rounded-lg border border-terminal-border bg-terminal-surface p-4 md:p-6">
            <div class="flex flex-col gap-2 border-b border-terminal-border pb-3 sm:flex-row sm:items-center sm:justify-between sm:gap-4">
                <A
                    href=category_href
                    attr:class="font-jetbrains text-xs font-semibold text-terminal-amber transition-colors hover:text-terminal-green"
                >
                    <span>"["</span>{category_title}<span>"]"</span>
                </A>
                <time class="font-jetbrains text-xs tabular-nums text-terminal-cyan">
                    {if language == "es" { "Publicado · " } else { "Published · " }}
                    {article.created_at().to_string_with_format("%b %d, %Y")}
                </time>
            </div>

            <h1 class="font-instrument text-3xl leading-tight font-bold tracking-tight text-terminal-text text-balance md:text-4xl">
                {article.title().to_string()}
            </h1>

            <p class="font-instrument text-base leading-relaxed text-terminal-muted text-pretty">
                {article.summary().to_string()}
            </p>

            <div class="flex flex-col gap-3 border-t border-terminal-border pt-3 sm:flex-row sm:items-center sm:justify-between sm:gap-4">
                <div class="flex items-center gap-3">
                    <img
                        src="/assets/images/author.jpg"
                        alt="Santiago Marulanda avatar"
                        class="h-10 w-10 shrink-0 rounded-full border border-terminal-border object-cover"
                    />
                    <div>
                        <p class="font-instrument text-sm leading-5 font-semibold text-terminal-text">
                            "Santiago Marulanda"
                        </p>
                        <p class="font-jetbrains text-xs text-terminal-muted">
                            {if language == "es" { "Desarrollador de software" } else { "Software Developer" }}
                        </p>
                    </div>
                </div>
            </div>
        </header>
    }
}
