use leptos::prelude::*;

use crate::adapters::driver::leptos_webui::views::components::common::ImageView;
use crate::application::domain::common::Image;
use crate::t;

#[component]
pub fn ArticleMediaSlider(
    slider_id: String,
    thumbnails: Vec<Image>,
    images: Vec<Image>,
    #[prop(into)] on_open: Callback<usize>,
) -> impl IntoView {
    let total_slides = images.len();
    let initial_caption = images
        .first()
        .map(|image| image.alt().to_string())
        .filter(|alt| !alt.trim().is_empty())
        .unwrap_or_else(|| format!("{} 1", t!("article_detail:image")));
    let initial_counter = format!("{:02} / {:02}", usize::from(total_slides > 0), total_slides);

    view! {
        <section
            class="article-media flex min-w-0 flex-col gap-4"
            data-slider=slider_id.clone()
            data-slider-image-fallback=t!("article_detail:image")
            data-slider-i18n-prev=t!("article_detail:previous_slide")
            data-slider-i18n-next=t!("article_detail:next_slide")
            data-slider-i18n-first=t!("article_detail:first_slide")
            data-slider-i18n-last=t!("article_detail:last_slide")
            data-slider-i18n-slide-x=t!("article_detail:go_to_slide", slide = "%s")
            data-slider-i18n-page-x=t!("article_detail:go_to_page", page = "%s")
            data-slider-i18n-play=t!("article_detail:start_autoplay")
            data-slider-i18n-pause=t!("article_detail:pause_autoplay")
            data-slider-i18n-carousel=t!("article_detail:carousel")
            data-slider-i18n-slide=t!("article_detail:slide")
            data-slider-i18n-select=t!("article_detail:select_slide")
            data-slider-i18n-slide-label=t!("article_detail:slide_label", current = "%s", total = "%s")
        >
            <header data-slider-header class="flex items-end justify-between gap-4 border-b border-terminal-border pb-2">
                <div class="flex min-w-0 flex-col gap-0.5">
                        <span class="font-jetbrains text-xs font-semibold text-terminal-green">
                            <span class="text-terminal-amber">"##"</span>
                            {t!("article_detail:gallery_eyebrow")}
                    </span>
                    <h2 class="truncate font-instrument text-2xl font-bold tracking-tight text-terminal-text">
                        {t!("article_detail:gallery_title")}
                    </h2>
                </div>
                <span data-slider-counter class="shrink-0 font-jetbrains text-xs tabular-nums text-terminal-cyan">
                    {initial_counter}
                </span>
            </header>

            <div class="overflow-hidden rounded-lg border border-terminal-border bg-terminal-surface">
                <div class="relative">
                    <div class="splide article-slider-main" id=format!("main-slider-{}", slider_id)>
                        <div class="splide__track">
                            <ul class="splide__list">
                                {images
                                    .into_iter()
                                    .enumerate()
                                    .map(|(index, image)| {
                                        view! {
                                            <li class="splide__slide opacity-60 [&.is-active]:opacity-100">
                                                <div class="relative aspect-video bg-terminal-elevated">
                                                    <button
                                                        type="button"
                                                        class="absolute right-3 top-3 z-10 rounded-md border border-terminal-border bg-terminal-bg/95 px-3 py-1.5 font-jetbrains text-xs font-medium text-terminal-green shadow-sm transition-colors hover:border-terminal-green focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-terminal-cyan"
                                                        on:click=move |_| on_open.run(index)
                                                    >
                                                {t!("article_detail:zoom")}
                                                    </button>
                                                    <ImageView
                                                        image=image.clone()
                                                        class="h-full w-full object-cover"
                                                        with_wrapper=false
                                                        loading=Some("lazy")
                                                        decoding=Some("async")
                                                    />
                                                </div>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>
                        </div>
                    </div>

                    <div class="pointer-events-none absolute inset-y-0 left-0 right-0 flex items-center justify-between px-3">
                        <button
                            type="button"
                            data-slider-prev
                            aria-label=t!("article_detail:previous_slide")
                            class="pointer-events-auto flex size-9 items-center justify-center rounded-md border border-terminal-border bg-terminal-bg text-sm font-bold text-terminal-text shadow-sm transition-colors hover:border-terminal-green hover:text-terminal-green focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-terminal-cyan"
                        >
                            "‹"
                        </button>
                        <button
                            type="button"
                            data-slider-next
                            aria-label=t!("article_detail:next_slide")
                            class="pointer-events-auto flex size-9 items-center justify-center rounded-md border border-terminal-border bg-terminal-bg text-sm font-bold text-terminal-text shadow-sm transition-colors hover:border-terminal-green hover:text-terminal-green focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-terminal-cyan"
                        >
                            "›"
                        </button>
                    </div>
                </div>

                <div class="flex items-center justify-between gap-4 border-t border-terminal-border px-4 py-3">
                    <span data-slider-caption class="min-w-0 truncate font-instrument text-xs text-terminal-muted">
                        {initial_caption}
                    </span>
                    <div data-slider-dots role="group" aria-label=t!("article_detail:slide_selector") class="flex shrink-0 items-center gap-1.5">
                        {(0..total_slides)
                            .map(|index| {
                                view! {
                                    <button
                                        type="button"
                                        data-slider-dot=index
                                        aria-label=t!("article_detail:go_to_slide", slide = index + 1)
                                        class=if index == 0 {
                                            "h-2 w-6 rounded-full bg-terminal-green transition-all"
                                        } else {
                                            "size-2 rounded-full bg-terminal-border transition-all"
                                        }
                                    ></button>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>

                <div class="splide article-slider-thumbnails border-t border-terminal-border bg-terminal-elevated/50 px-4 py-2.5" id=format!("thumbnail-slider-{}", slider_id)>
                    <div class="splide__track">
                        <ul class="splide__list">
                            {thumbnails
                                .into_iter()
                                .map(|image| {
                                    view! {
                                        <li class="splide__slide">
                                            <ImageView
                                                image=image
                                                class="h-14 w-full object-cover"
                                                with_wrapper=false
                                                loading=Some("lazy")
                                                decoding=Some("async")
                                            />
                                        </li>
                                    }
                                })
                                .collect_view()}
                        </ul>
                    </div>
                </div>
            </div>
        </section>
    }
}
