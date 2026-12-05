use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_location, use_params_map};

use crate::adapters::driver::leptos_webui::controllers::article_detail_controller;
use crate::adapters::driver::leptos_webui::views::components::blog::ArticleContentRenderer;
use crate::adapters::driver::leptos_webui::views::components::blog::ArticleContentTable;
use crate::adapters::driver::leptos_webui::views::components::blog::ArticleHeader;
use crate::adapters::driver::leptos_webui::views::components::common::UnexpectedError;
use crate::adapters::driver::leptos_webui::views::components::common::{ImageView, SeoMetaTags};
use crate::application::domain::article::{Article, ArticleContent};

#[component]
pub fn BlogDetailPage() -> impl IntoView {
    let language = use_params_map()
        .get_untracked()
        .get("lang")
        .unwrap_or("en".into());
    let slug = use_location().pathname.read_untracked().to_string();

    let page_data = OnceResource::new(article_detail_controller(language.clone(), slug));

    view! {
        <Suspense fallback=move || { view! { <div>"Loading..."</div> } }>
            {move || {
                page_data
                .get()
                .map(|data| {
                    if let Err(_) = data {
                        return view! { <UnexpectedError /> }.into_any();
                    }

                    let article: Article = data.unwrap();
                    let table_of_contents_items = article.content_table().clone();
                    let reading_time = estimate_reading_time(&article);
                    let article_body_content = article_body_content(&article);
                    let articles_path = if language == "es" { "/es/articulos" } else { "/articles" };

                    view! {
                        <SeoMetaTags metatags=article.metatags().clone() />
                        <link rel="stylesheet" href="/assets/plugins/prismjs/prism-tomorrow.min.css" />
                        <link rel="stylesheet" href="/assets/plugins/prismjs/prism-toolbar.min.css" />
                        {article.has_slider().then(|| {
                            view! {
                                <link rel="stylesheet" href="/assets/plugins/splidejs/css/splide.min.css" />
                                <script src="/assets/plugins/splidejs/js/splide.min.js"></script>
                            }
                        })}

                        <div id="top" class="article-shell w-full py-6 md:py-8">
                            <div class="mb-5 flex items-center justify-between gap-4 font-jetbrains text-xs text-terminal-muted md:mb-6">
                                <A href=articles_path attr:class="text-terminal-cyan transition-colors hover:text-terminal-green">
                                    "← cd ../articles"
                                </A>
                                <span class="shrink-0 tabular-nums">
                                    {if language == "es" { format!("lectura: ~{reading_time} min") } else { format!("reading_time: ~{reading_time} min") }}
                                </span>
                            </div>

                            <div class="grid grid-cols-1 items-start gap-6 lg:grid-cols-12 lg:gap-8">
                                <article class="min-w-0 lg:col-span-8">
                                    <ArticleHeader article=article.clone() language=language.clone() />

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

                                    <ArticleContentRenderer
                                        content=article_body_content
                                        language=language.clone()
                                    />
                                </article>
                                <div class="min-w-0 lg:sticky lg:top-6 lg:col-span-4 lg:self-start">
                                    <ArticleContentTable
                                        items=table_of_contents_items
                                        articles_path=articles_path.to_string()
                                        language=language.clone()
                                    />
                                </div>
                            </div>
                        </div>

                        <script>
                            "
                                (() => {
                                window.Prism = window.Prism || {};
                                window.Prism.manual = true;

                                if (!window.__articlePrismAssetsPromise && !window.__articlePrismAssetsLoaded) {
                                    window.__articlePrismAssetsPromise = [
                                        '/assets/plugins/prismjs/prism-core.min.js',
                                        '/assets/plugins/prismjs/prism-toolbar.min.js',
                                        '/assets/plugins/prismjs/prism-copy-to-clipboard.min.js',
                                        '/assets/plugins/prismjs/prism-autoloader.min.js',
                                    ].reduce((loading, source) => loading.then(() => new Promise((resolve, reject) => {
                                        const script = document.createElement('script');
                                        script.src = source;
                                        script.async = false;
                                        script.onload = resolve;
                                        script.onerror = () => {
                                            script.remove();
                                            reject(new Error(`Unable to load ${source}`));
                                        };
                                        document.head.appendChild(script);
                                    })), Promise.resolve())
                                      .then(() => { window.__articlePrismAssetsLoaded = true; })
                                      .catch((error) => {
                                          window.__articlePrismAssetsPromise = null;
                                          console.error(error);
                                      });
                                }

                                const initArticleDetail = (attempt = 0) => {
                                    if (window.__articleDetailInitTimer) {
                                        window.clearTimeout(window.__articleDetailInitTimer);
                                        window.__articleDetailInitTimer = null;
                                    }

                                    if (window.__articleTableOfContentsCleanup) {
                                        window.__articleTableOfContentsCleanup();
                                    }

                                    window.__articleTableOfContentsCleanup = null;

                                    const prismElements = document.querySelectorAll('pre code, code[class*=\"language-\"]');
                                    const sliderElements = document.querySelectorAll('[data-slider]');
                                    const prismReady = prismElements.length === 0 || (
                                        window.__articlePrismAssetsLoaded === true &&
                                        window.Prism && typeof window.Prism.highlightElement === 'function'
                                    );
                                    const splideReady = sliderElements.length === 0 || typeof window.Splide === 'function';
                                    const setHydrationSafeText = (element, value) => {
                                        const textNode = Array.from(element.childNodes).find(function(node) {
                                            return node.nodeType === Node.TEXT_NODE;
                                        });
                                        if (textNode) {
                                            textNode.nodeValue = value;
                                        }
                                    };

                                    if ((!prismReady || !splideReady) && attempt < 60) {
                                        window.__articleDetailInitTimer = window.setTimeout(function() {
                                            initArticleDetail(attempt + 1);
                                        }, 50);
                                        return;
                                    }

                                    if (window.Prism && typeof window.Prism.highlightElement === 'function') {
                                        const languageAliases = {
                                            sh: 'bash',
                                            shell: 'bash',
                                            zsh: 'bash',
                                            js: 'javascript',
                                            ts: 'typescript',
                                            py: 'python',
                                            rs: 'rust',
                                            plaintext: 'plain',
                                            text: 'plain',
                                        };

                                        const languageLabels = {
                                            bash: 'Bash',
                                            javascript: 'JavaScript',
                                            typescript: 'TypeScript',
                                            python: 'Python',
                                            rust: 'Rust',
                                            plain: 'Plain text',
                                            markup: 'HTML',
                                            html: 'HTML',
                                            css: 'CSS',
                                            json: 'JSON',
                                            yaml: 'YAML',
                                            toml: 'TOML',
                                            sql: 'SQL',
                                        };

                                        if (window.Prism.plugins && window.Prism.plugins.autoloader) {
                                            window.Prism.plugins.autoloader.languages_path = 'https://cdnjs.cloudflare.com/ajax/libs/prism/1.29.0/components/';
                                        }

                                        prismElements.forEach(function(element) {
                                            if (element.dataset.prismReady === 'true') {
                                                return;
                                            }

                                            element.classList.remove('hljs');
                                            element.removeAttribute('data-hljs-ready');

                                            const languageClass = Array.from(element.classList).find(function(className) {
                                                return className.startsWith('language-');
                                            });

                                            if (languageClass) {
                                                const rawLanguage = languageClass.replace('language-', '').toLowerCase();
                                                const normalizedLanguage = languageAliases[rawLanguage] || rawLanguage;

                                                if (normalizedLanguage !== rawLanguage) {
                                                    element.classList.remove(languageClass);
                                                    element.classList.add(`language-${normalizedLanguage}`);
                                                }

                                                if (element.parentElement && element.parentElement.tagName === 'PRE') {
                                                    element.parentElement.dataset.languageLabel = languageLabels[normalizedLanguage] || normalizedLanguage;
                                                }
                                            } else if (element.parentElement && element.parentElement.tagName === 'PRE') {
                                                element.classList.add('language-plain');
                                                element.parentElement.dataset.languageLabel = 'Plain text';
                                            }

                                            window.Prism.highlightElement(element);
                                            element.dataset.prismReady = 'true';
                                        });
                                    }

                                    if (typeof window.Splide === 'function') {
                                        sliderElements.forEach(function(element) {
                                            if (element.dataset.sliderMounted === 'true') {
                                                return;
                                            }

                                            let identifier = element.dataset.slider;

                                            var main = new Splide(`#main-slider-${identifier}`, {
                                                type      : 'fade',
                                                rewind    : true,
                                                pagination: false,
                                                arrows    : false,
                                                drag      : true,
                                              } );

                                              var thumbnails = new Splide(`#thumbnail-slider-${identifier}`, {
                                                perPage     : 3,
                                                fixedHeight : 56,
                                                gap         : 10,
                                                rewind      : true,
                                                pagination  : false,
                                                arrows      : false,
                                                isNavigation: true,
                                                focus       : 'center',
                                                breakpoints : {
                                                  600: {
                                                    perPage    : 3,
                                                    fixedHeight: 48,
                                                    gap        : 8,
                                                  },
                                                },
                                              } );

                                              main.sync( thumbnails );
                                              main.mount();
                                              thumbnails.mount();

                                            const counter = element.querySelector('[data-slider-counter]');
                                            const caption = element.querySelector('[data-slider-caption]');
                                            const dots = Array.from(element.querySelectorAll('[data-slider-dot]'));
                                            const updateSliderDetails = function(index) {
                                                const currentIndex = typeof index === 'number' ? index : main.index;
                                                const slide = main.Components.Slides.getAt(currentIndex);
                                                const image = slide && slide.slide.querySelector('img');

                                                if (counter) {
                                                    setHydrationSafeText(counter, String(currentIndex + 1).padStart(2, '0') + ' / ' + String(main.length).padStart(2, '0'));
                                                }
                                                if (caption && image) {
                                                    setHydrationSafeText(caption, image.alt || (element.dataset.sliderImageFallback + ' ' + String(currentIndex + 1)));
                                                }
                                                dots.forEach(function(dot, dotIndex) {
                                                    dot.className = dotIndex === currentIndex
                                                        ? 'h-2 w-6 rounded-full bg-terminal-green transition-all'
                                                        : 'size-2 rounded-full bg-terminal-border transition-all';
                                                    dot.setAttribute('aria-current', dotIndex === currentIndex ? 'true' : 'false');
                                                });
                                            };

                                            main.on('mounted move', updateSliderDetails);
                                            element.querySelector('[data-slider-prev]').addEventListener('click', function() { main.go('<'); });
                                            element.querySelector('[data-slider-next]').addEventListener('click', function() { main.go('>'); });
                                            dots.forEach(function(dot, dotIndex) {
                                                dot.addEventListener('click', function() { main.go(dotIndex); });
                                            });
                                            updateSliderDetails(main.index);
                                              element.dataset.sliderMounted = 'true';
                                        });
                                    }

                                    const articleContent = document.querySelector('[data-article-content]');
                                    const tableOfContentsItems = Array.from(document.querySelectorAll('[data-article-table-of-contents-index]'));

                                    if (articleContent && tableOfContentsItems.length > 0) {
                                        const articleHeadings = Array.from(articleContent.querySelectorAll('h1, h2, h3'));
                                        const trackedHeadingCount = Math.min(articleHeadings.length, tableOfContentsItems.length);
                                        const trackedArticleHeadings = articleHeadings.slice(0, trackedHeadingCount);

                                        const getCurrentHeadingIndex = () => {
                                            for (let index = trackedArticleHeadings.length - 1; index >= 0; index -= 1) {
                                                if (trackedArticleHeadings[index].getBoundingClientRect().top <= 156) {
                                                    return index;
                                                }
                                            }

                                            return trackedArticleHeadings.length > 0 ? 0 : null;
                                        };

                                        const setActiveTableOfContentsItem = (headingIndex) => {
                                            document.querySelectorAll('[data-article-table-of-contents-index].is-active').forEach(function(item) {
                                                item.classList.remove('is-active');
                                                item.removeAttribute('aria-current');
                                            });

                                            if (typeof headingIndex !== 'number' || Number.isNaN(headingIndex)) {
                                                return;
                                            }

                                            document.querySelectorAll(`[data-article-table-of-contents-index=\"${headingIndex}\"]`).forEach(function(item) {
                                                item.classList.add('is-active');
                                                item.setAttribute('aria-current', 'location');
                                            });
                                        };

                                        setActiveTableOfContentsItem(getCurrentHeadingIndex());

                                        if ('IntersectionObserver' in window && trackedArticleHeadings.length > 0) {
                                            const observer = new IntersectionObserver(function(entries) {
                                                const visibleHeadingIndexes = entries
                                                    .filter(function(entry) {
                                                        return entry.isIntersecting;
                                                    })
                                                    .map(function(entry) {
                                                        return trackedArticleHeadings.indexOf(entry.target);
                                                    })
                                                    .filter(function(headingIndex) {
                                                        return headingIndex >= 0;
                                                    })
                                                    .sort(function(a, b) {
                                                        return a - b;
                                                    });

                                                if (visibleHeadingIndexes.length > 0) {
                                                    setActiveTableOfContentsItem(visibleHeadingIndexes[0]);
                                                    return;
                                                }

                                                setActiveTableOfContentsItem(getCurrentHeadingIndex());
                                            }, {
                                                rootMargin: '-132px 0px -58% 0px',
                                                threshold: [0, 0.2, 0.5, 1],
                                            });

                                            trackedArticleHeadings.forEach(function(heading) {
                                                observer.observe(heading);
                                            });

                                            window.__articleTableOfContentsCleanup = function() {
                                                observer.disconnect();
                                            };
                                        }
                                    }
                                };

                                if (document.readyState === 'loading') {
                                    document.addEventListener('DOMContentLoaded', initArticleDetail, { once: true });
                                } else {
                                    initArticleDetail();
                                }
                                })();"
                        </script>
                    }.into_any()
                })
            }}
        </Suspense>
    }
}

fn estimate_reading_time(article: &Article) -> usize {
    let mut word_count = article.summary().to_string().split_whitespace().count();

    for block in article.content() {
        if let crate::application::domain::article::ArticleContent::Text(text) = block {
            let mut in_tag = false;
            let plain_text = text
                .to_string()
                .chars()
                .filter_map(|character| match character {
                    '<' => {
                        in_tag = true;
                        None
                    }
                    '>' => {
                        in_tag = false;
                        None
                    }
                    _ if in_tag => None,
                    _ => Some(character),
                })
                .collect::<String>();
            word_count += plain_text.split_whitespace().count();
        }
    }

    (word_count / 200).max(1) + usize::from(word_count % 200 != 0)
}

fn article_body_content(article: &Article) -> Vec<ArticleContent> {
    let mut content = article.content().clone();

    if matches!(
        content.first(),
        Some(ArticleContent::Image(image)) if image.url() == article.thumbnail().url()
    ) {
        content.remove(0);
    }

    content
}
