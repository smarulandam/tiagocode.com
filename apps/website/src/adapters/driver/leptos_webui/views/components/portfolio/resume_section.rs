use leptos::prelude::*;

use crate::application::domain::common::{Document, Timeline};

#[component]
pub fn ResumeSection(
    title: String,
    text: String,
    education: Timeline,
    experience: Timeline,
    cv_document: Option<Document>,
    language: String,
) -> impl IntoView {
    let cv_url = cv_document.map(|document| document.url().to_string());
    let experience_items = experience.items().to_vec();
    let education_items = education.items().to_vec();
    let education_title = if language == "es" {
        "Educación"
    } else {
        "Education"
    };
    let education_description = if language == "es" {
        "Formación académica y certificaciones técnicas."
    } else {
        "Academic background and technical certifications."
    };

    view! {
        <aside id="resume" class="flex min-w-0 flex-col gap-6">
            <section class="flex min-w-0 flex-col gap-4">
                <header class="flex flex-col gap-[0.4rem]">
                    <p class="m-0 font-jetbrains text-xs font-semibold leading-[1.5] text-terminal-green" aria-hidden="true">
                        <span class="text-terminal-amber">"$"</span> " cat ./resume.md"
                    </p>
                    <div class="flex items-end justify-between gap-3">
                        <h2 class="m-0 min-w-0 text-2xl font-bold leading-[1.25] tracking-[-0.025em] text-terminal-text">{title}</h2>
                        {cv_url.map(|url| view! {
                            <a class="flex-none font-jetbrains text-xs leading-[1.4] text-terminal-cyan no-underline hover:underline" href=url target="_blank" rel="noopener noreferrer">"[resume.pdf]"</a>
                        })}
                    </div>
                    <p class="m-0 text-base leading-[1.65] text-terminal-muted [text-wrap:pretty]">{text}</p>
                </header>

                <div class="flex flex-col rounded-lg border border-terminal-border bg-terminal-surface p-5 max-md:p-4">
                    {experience_items.into_iter().map(|item| view! {
                        <article class="border-terminal-border pb-[0.8rem] not-first:border-t not-first:pt-[0.8rem] last:pb-0">
                            <div class="flex items-start justify-between gap-2 font-jetbrains text-xs leading-[1.45] text-terminal-muted max-compact:flex-col max-compact:gap-[0.1rem]">
                                <span class="min-w-0 font-semibold text-terminal-green">{format!("## {}", item.subtitle().to_string())}</span>
                                <time class="flex-none whitespace-nowrap text-right max-compact:text-left max-compact:whitespace-normal">{item.date().to_string()}</time>
                            </div>
                            <h3 class="mb-0 mt-[0.3rem] text-sm font-semibold leading-[1.4] text-terminal-text">{item.title().to_string()}</h3>
                        </article>
                    }).collect_view()}
                </div>
            </section>

            <section id="education" class="flex min-w-0 flex-col gap-4">
                <header class="flex flex-col gap-[0.4rem]">
                    <p class="m-0 font-jetbrains text-xs font-semibold leading-[1.5] text-terminal-green" aria-hidden="true">
                        <span class="text-terminal-amber">"$"</span> " cat ./education.md"
                    </p>
                    <h2 class="m-0 text-2xl font-bold leading-[1.25] tracking-[-0.025em] text-terminal-text">{education_title}</h2>
                    <p class="m-0 text-base leading-[1.65] text-terminal-muted [text-wrap:pretty]">{education_description}</p>
                </header>
                <div class="flex flex-col rounded-lg border border-terminal-border bg-terminal-surface p-5 max-md:p-4">
                    {education_items.into_iter().map(|item| view! {
                        <article class="border-terminal-border pb-[0.8rem] not-first:border-t not-first:pt-[0.8rem] last:pb-0">
                            <div class="flex items-start justify-between gap-2 font-jetbrains text-xs leading-[1.45] text-terminal-muted max-compact:flex-col max-compact:gap-[0.1rem]">
                                <span class="min-w-0 font-semibold text-terminal-green">{format!("## {}", item.subtitle().to_string())}</span>
                                <time class="flex-none whitespace-nowrap text-right max-compact:text-left max-compact:whitespace-normal">{item.date().to_string()}</time>
                            </div>
                            <h3 class="mb-0 mt-[0.3rem] text-sm font-semibold leading-[1.4] text-terminal-text">{item.title().to_string()}</h3>
                        </article>
                    }).collect_view()}
                </div>
            </section>
        </aside>
    }
}
