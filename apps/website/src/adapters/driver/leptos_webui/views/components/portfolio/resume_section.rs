use leptos::prelude::*;

use crate::application::domain::common::Timeline;
use crate::t;

#[component]
pub fn ResumeSection(
    title: String,
    text: String,
    education: Timeline,
    experience: Timeline,
) -> impl IntoView {
    let experience_items = experience.items().to_vec();
    let education_items = education.items().to_vec();
    view! {
        <aside id="resume" class="flex flex-col gap-6 min-w-0">
            <section class="flex flex-col gap-4 min-w-0">
                <header class="flex flex-col gap-[0.4rem]">
                    <p
                        class="m-0 text-xs font-semibold font-jetbrains leading-[1.5] text-terminal-green"
                        aria-hidden="true"
                    >
                        <span class="text-terminal-amber">"$"</span>
                        {format!(" cat ./{}", t!("home:resume_file"))}
                    </p>
                    <div class="flex gap-3 justify-between items-end">
                        <h2 class="m-0 min-w-0 text-2xl font-bold leading-[1.25] tracking-[-0.025em] text-terminal-text">
                            {title}
                        </h2>
                    </div>
                    <p class="m-0 text-base leading-[1.65] text-terminal-muted [text-wrap:pretty]">{text}</p>
                </header>

                <div class="flex flex-col p-5 rounded-lg border border-terminal-border bg-terminal-surface max-md:p-4">
                    {experience_items
                        .into_iter()
                        .map(|item| {
                            view! {
                                <div class="last:pb-0 border-terminal-border pb-[0.8rem] not-first:border-t not-first:pt-[0.8rem]">
                                    <div class="flex gap-2 justify-between items-start text-xs font-jetbrains leading-[1.45] text-terminal-muted max-compact:flex-col max-compact:gap-[0.1rem]">
                                        {if let Some(link) = item.link() {
                                            view! {
                                                <a
                                                    href=link.url().to_string()
                                                    target="_blank"
                                                    rel="noopener noreferrer"
                                                    class="no-underline hover:underline"
                                                >
                                                    <span class="min-w-0 font-semibold text-terminal-green">
                                                        {format!("## {}", item.subtitle().as_str())}
                                                    </span>
                                                    <span
                                                        class="ml-1 text-xs font-jetbrains leading-[1.4] text-terminal-muted"
                                                        aria-hidden="true"
                                                    >
                                                        " →"
                                                    </span>
                                                </a>
                                            }
                                                .into_any()
                                        } else {
                                            view! {
                                                <span class="min-w-0 font-semibold text-terminal-green">
                                                    {format!("## {}", item.subtitle().as_str())}
                                                </span>
                                            }
                                                .into_any()
                                        }}
                                        <time class="flex-none text-right whitespace-nowrap max-compact:text-left max-compact:whitespace-normal">
                                            {item.date().to_string()}
                                        </time>
                                    </div>
                                    <h3 class="mb-0 text-sm font-semibold mt-[0.3rem] leading-[1.4] text-terminal-text">
                                        {item.title().to_string()}
                                    </h3>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </section>

            <section id="education" class="flex flex-col gap-4 min-w-0">
                <header class="flex flex-col gap-[0.4rem]">
                    <p
                        class="m-0 text-xs font-semibold font-jetbrains leading-[1.5] text-terminal-green"
                        aria-hidden="true"
                    >
                        <span class="text-terminal-amber">"$"</span>
                        {format!(" cat ./{}", t!("home:education_file"))}
                    </p>
                    <h2 class="m-0 text-2xl font-bold leading-[1.25] tracking-[-0.025em] text-terminal-text">
                        {t!("home:education_title")}
                    </h2>
                    <p class="m-0 text-base leading-[1.65] text-terminal-muted [text-wrap:pretty]">
                        {t!("home:education_description")}
                    </p>
                </header>
                <div class="flex flex-col p-5 rounded-lg border border-terminal-border bg-terminal-surface max-md:p-4">
                    {education_items
                        .into_iter()
                        .map(|item| {
                            view! {
                                <div class="last:pb-0 border-terminal-border pb-[0.8rem] not-first:border-t not-first:pt-[0.8rem]">
                                    <div class="flex gap-2 justify-between items-start text-xs font-jetbrains leading-[1.45] text-terminal-muted max-compact:flex-col max-compact:gap-[0.1rem]">
                                        <span class="min-w-0 font-semibold text-terminal-green">
                                            {format!("## {}", item.subtitle().as_str())}
                                        </span>
                                        <time class="flex-none text-right whitespace-nowrap max-compact:text-left max-compact:whitespace-normal">
                                            {item.date().to_string()}
                                        </time>
                                    </div>
                                    <h3 class="mb-0 text-sm font-semibold mt-[0.3rem] leading-[1.4] text-terminal-text">
                                        {item.title().to_string()}
                                    </h3>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </section>
        </aside>
    }
}
