use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

use super::ArticleCard;
use crate::adapters::driver::leptos_webui::views::components::common::Pill;
use crate::application::domain::article::{Article, Category};

#[component]
pub fn ArticleListSection(categories: Vec<Category>, articles: Vec<Article>) -> impl IntoView {
    let route_params = use_params_map().get_untracked();
    let language = route_params.get("lang").unwrap_or("en".into());
    let active_category = route_params.get("category");
    let has_active_category = active_category.is_some();
    let is_spanish = language == "es";
    let are_articles_empty = articles.is_empty();
    let articles_link = if is_spanish {
        "/es/articulos"
    } else {
        "/articles"
    };
    let article_total = articles.len();
    let category_total = categories.len();
    let article_count = if is_spanish {
        format!(
            "{article_total} {}",
            if article_total == 1 {
                "artículo"
            } else {
                "artículos"
            }
        )
    } else {
        format!(
            "{article_total} {}",
            if article_total == 1 {
                "article"
            } else {
                "articles"
            }
        )
    };
    let category_count = if is_spanish {
        format!(
            "{category_total} {}",
            if category_total == 1 { "tema" } else { "temas" }
        )
    } else {
        format!(
            "{category_total} {}",
            if category_total == 1 {
                "topic"
            } else {
                "topics"
            }
        )
    };
    let mobile_count = if is_spanish {
        format!("{article_total} publicaciones")
    } else {
        format!("{article_total} posts")
    };

    view! {
        <div class="flex flex-col gap-6 font-jetbrains max-md:gap-5">
            <section class="flex flex-col gap-3 rounded-lg border border-terminal-border bg-terminal-surface p-4 max-md:gap-[0.65rem] max-md:p-[0.875rem]" aria-label="Articles header and categories">
                <div class="flex items-start justify-between gap-4 max-md:gap-2">
                    <div class="flex min-w-0 flex-1 flex-col gap-1">
                        <p class="m-0 font-jetbrains text-xs font-semibold text-terminal-green">
                            <span class="text-terminal-amber">"$"</span>
                            {if is_spanish { " ls -la ./articulos" } else { " ls -la ./articles" }}
                            <span class="font-normal text-terminal-muted">
                                {if is_spanish { " · ARTÍCULOS TÉCNICOS" } else { " · MY TECH ARTICLES" }}
                            </span>
                        </p>
                        <h1 class="m-0 font-instrument text-2xl font-bold leading-[1.2] tracking-[-0.02em] text-terminal-text max-md:text-xl">
                            "Blog"
                        </h1>
                        <p class="m-0 font-instrument text-base leading-[1.5] text-terminal-muted [text-wrap:pretty]">
                            {if is_spanish {
                                "Retos reales de programación, backend, herramientas Unix y proyectos de hardware."
                            } else {
                                "Real-world coding challenges, backend lessons, Unix tooling, and hardware builds."
                            }}
                        </p>
                    </div>
                    <span class="flex-none whitespace-nowrap rounded-full bg-terminal-green-dim px-[0.55rem] py-[0.2rem] text-xs tabular-nums text-terminal-green max-md:hidden">
                        {format!("{article_count} · {category_count}")}
                    </span>
                    <span class="hidden flex-none whitespace-nowrap rounded-full bg-terminal-green-dim px-[0.55rem] py-[0.2rem] text-xs tabular-nums text-terminal-green max-md:inline-flex">{mobile_count}</span>
                </div>

                <div
                    class="flex flex-wrap items-center gap-[0.4rem] border-t border-terminal-border pt-3"
                    role="group"
                    aria-label=if is_spanish { "Filtrar artículos por categoría" } else { "Filter articles by category" }
                >
                    <Pill
                        link=articles_link.to_string()
                        text=if is_spanish { "Todos".to_string() } else { "All".to_string() }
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

            <section class="overflow-hidden rounded-lg border border-terminal-border bg-terminal-surface" aria-label="Articles list">
                <Show
                    when=move || !are_articles_empty
                    fallback=move || view! {
                        <div class="flex flex-col items-center gap-2 px-6 py-10 text-center">
                            <p class="m-0 text-sm text-terminal-amber">{if is_spanish { "0 artículos en ./articulos" } else { "0 matching files in ./articles" }}</p>
                            <span class="font-instrument text-base leading-[1.5] text-terminal-muted">{if is_spanish {
                                "No hay artículos publicados con esta categoría. Elegí otra para continuar."
                            } else {
                                "No articles are published under this category yet. Choose another category to continue."
                            }}</span>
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
                            read_label=if is_spanish { "Leer artículo →" } else { "Read article →" }
                        />
                    }).collect_view()}
                </Show>
            </section>
        </div>
    }
}
