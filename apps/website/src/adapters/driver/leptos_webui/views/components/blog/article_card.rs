use leptos::prelude::*;
use leptos_router::components::A;

use crate::adapters::driver::leptos_webui::views::components::common::ImageView;
use crate::application::domain::article::Category;
use crate::application::domain::common::Image;

#[component]
pub fn ArticleCard(
    date: String,
    slug: String,
    title: String,
    summary: String,
    thumbnail: Image,
    category: Category,
    read_label: &'static str,
) -> impl IntoView {
    let cta_label = format!("{}: {}", read_label.trim_end_matches(" →"), title);
    let category_href = category.slug().to_string();
    let category_label = format!("[{}]", category.title().to_string());

    view! {
        <article class="group grid min-w-0 grid-cols-[11rem_minmax(0,1fr)_auto] items-center gap-6 border-b border-terminal-border px-6 py-5 transition-colors duration-[140ms] last:border-b-0 hover:bg-terminal-elevated max-md:grid-cols-[6rem_minmax(0,1fr)] max-md:items-start max-md:gap-3 max-md:px-[0.875rem] max-md:py-[0.875rem]">
            <div class="mt-[0.1rem] h-28 w-44 overflow-hidden rounded-md border border-terminal-border bg-terminal-bg max-md:h-16 max-md:w-24">
                <ImageView image=thumbnail class="h-full w-full object-cover transition duration-300 group-hover:scale-[1.02]" />
            </div>
            <div class="flex min-w-0 flex-col items-start gap-[0.4rem] max-md:gap-[0.3rem]">
                <div class="flex flex-wrap items-center gap-3 text-xs tabular-nums max-md:gap-[0.45rem]">
                    <span class="text-terminal-cyan">
                    {date}
                    </span>
                    <A href=category_href attr:class="text-terminal-amber">
                        {category_label}
                    </A>
                </div>
                <h2 class="m-0 font-instrument text-lg font-semibold leading-[1.35] max-md:text-base">
                    <A href=slug.clone() attr:class="text-terminal-text transition-colors duration-[140ms] hover:text-terminal-green">
                        {title}
                    </A>
                </h2>
                <p class="m-0 line-clamp-2 max-w-[52rem] overflow-hidden font-instrument text-base leading-[1.5] text-terminal-muted [text-wrap:pretty] max-md:line-clamp-3">
                    {summary}
                </p>
                <A
                    href=slug
                    attr:aria-label=cta_label
                    attr:class="whitespace-nowrap text-xs font-medium text-terminal-green hover:underline hover:underline-offset-[0.2rem]"
                >
                    {read_label}
                </A>
            </div>
        </article>
    }
}
