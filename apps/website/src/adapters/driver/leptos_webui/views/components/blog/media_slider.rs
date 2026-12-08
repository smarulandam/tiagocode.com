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
            aria-label=t!("article_detail:gallery_title")
            class="flex flex-col gap-4 min-w-0 article-media"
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
            <header
                data-slider-header
                class="flex gap-4 justify-between items-center pb-2 border-b border-terminal-border"
            >
                <div class="flex items-center min-w-0">
                    <small class="text-sm font-medium truncate font-jetbrains text-terminal-green">
                        {t!("article_detail:gallery_title")}
                    </small>
                </div>
                <span data-slider-counter class="text-xs tabular-nums shrink-0 font-jetbrains text-terminal-cyan">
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
                                            <li class="opacity-60 splide__slide [&.is-active]:opacity-100">
                                                <div class="relative aspect-video bg-terminal-elevated">
                                                    <button
                                                        type="button"
                                                        class="absolute top-3 right-3 z-10 py-1.5 px-3 text-xs font-medium rounded-md border shadow-sm transition-colors focus-visible:ring-2 focus-visible:outline-none border-terminal-border bg-terminal-bg/95 font-jetbrains text-terminal-green hover:border-terminal-green focus-visible:ring-terminal-cyan"
                                                        on:click=move |_| on_open.run(index)
                                                    >
                                                        {t!("article_detail:zoom")}
                                                    </button>
                                                    <ImageView
                                                        image=image.clone()
                                                        class="object-cover w-full h-full"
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

                    <div class="flex absolute inset-y-0 right-0 left-0 justify-between items-center px-3 pointer-events-none">
                        <button
                            type="button"
                            data-slider-prev
                            aria-label=t!("article_detail:previous_slide")
                            class="flex justify-center items-center text-sm font-bold rounded-md border shadow-sm transition-colors pointer-events-auto focus-visible:ring-2 focus-visible:outline-none size-9 border-terminal-border bg-terminal-bg text-terminal-text hover:border-terminal-green hover:text-terminal-green focus-visible:ring-terminal-cyan"
                        >
                            "‹"
                        </button>
                        <button
                            type="button"
                            data-slider-next
                            aria-label=t!("article_detail:next_slide")
                            class="flex justify-center items-center text-sm font-bold rounded-md border shadow-sm transition-colors pointer-events-auto focus-visible:ring-2 focus-visible:outline-none size-9 border-terminal-border bg-terminal-bg text-terminal-text hover:border-terminal-green hover:text-terminal-green focus-visible:ring-terminal-cyan"
                        >
                            "›"
                        </button>
                    </div>
                </div>

                <div class="flex gap-4 justify-between items-center py-3 px-4 border-t border-terminal-border">
                    <span data-slider-caption class="min-w-0 text-xs truncate font-instrument text-terminal-muted">
                        {initial_caption}
                    </span>
                    <div
                        data-slider-dots
                        role="group"
                        aria-label=t!("article_detail:slide_selector")
                        class="flex gap-1.5 items-center shrink-0"
                    >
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

                <div
                    class="py-2.5 px-4 border-t splide article-slider-thumbnails border-terminal-border bg-terminal-elevated/50"
                    id=format!("thumbnail-slider-{}", slider_id)
                >
                    <div class="splide__track">
                        <ul class="splide__list">
                            {thumbnails
                                .into_iter()
                                .map(|image| {
                                    view! {
                                        <li class="splide__slide">
                                            <ImageView
                                                image=image
                                                class="object-cover w-full h-14"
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
