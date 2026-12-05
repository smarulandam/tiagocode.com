use leptos::prelude::*;

use super::{AboutMeSection, FeaturedArticlesSection, ResumeSection};
use crate::adapters::driver::leptos_webui::views::components::common::ImageView;
use crate::application::domain::layout::{MenuItem, MenuTree};
use crate::application::domain::portfolio::PortfolioSection;

#[component]
pub fn PortfolioSectionRenderer(
    sections: Vec<PortfolioSection>,
    social_menu: Option<MenuTree>,
    language: String,
) -> impl IntoView {
    let about = sections.iter().find_map(|section| match section {
        PortfolioSection::AboutMe(about) => Some(about),
        _ => None,
    });
    let resume = sections.iter().find_map(|section| match section {
        PortfolioSection::Resume(resume) => Some(resume),
        _ => None,
    });
    let blogs = sections.iter().find_map(|section| match section {
        PortfolioSection::Blogs(blogs) => Some(blogs),
        _ => None,
    });
    let social_items = social_menu
        .map(|menu| menu.items().clone())
        .unwrap_or_default();
    let cv_document = about.map(|about| about.cv_document().clone());

    view! {
        <div class="mx-auto flex w-full max-w-6xl flex-col gap-8 px-6 font-instrument text-terminal-text max-md:gap-6 max-md:px-4">
            {about.map(|about| view! {
                <AboutMeSection
                    subtitle=about.subtitle().to_string()
                    title=about.title().to_string()
                    text=about.text().to_string()
                    skills=about.skills().clone()
                    profile_picture=about.profile_picture().clone()
                    years_of_experience=*about.years_of_experience()
                />
            })}

            <div class="grid grid-cols-[minmax(0,7fr)_minmax(0,5fr)] items-start gap-6 max-md:grid-cols-1">
                <div class="flex min-w-0 flex-col gap-6">
                    {blogs.map(|blogs| view! {
                        <FeaturedArticlesSection
                            title=blogs.title().to_string()
                            text=blogs.text().to_string()
                            articles=blogs.articles().clone()
                        />
                    })}
                    <HomepageSocialSection items=social_items.clone() language=language.clone() />
                </div>

                {resume.map(|resume| view! {
                    <ResumeSection
                        title=resume.title().to_string()
                        text=resume.text().to_string()
                        education=resume.education().clone()
                        experience=resume.experience().clone()
                        cv_document=cv_document.clone()
                        language=language.clone()
                    />
                })}
            </div>
        </div>
    }
}

#[component]
fn HomepageSocialSection(items: Vec<MenuItem>, language: String) -> impl IntoView {
    let title = if language == "es" {
        "Conectemos"
    } else {
        "Let’s connect"
    };
    let description = if language == "es" {
        "Abierto a conversar sobre ingeniería backend, ideas de código abierto y comentarios sobre escritura técnica."
    } else {
        "Open to backend engineering conversations, open-source ideas, and technical writing feedback."
    };

    view! {
        <section id="connect" class="flex min-w-0 flex-col gap-4">
            <header class="flex flex-col gap-[0.4rem]">
                <p class="m-0 font-jetbrains text-xs font-semibold leading-[1.5] text-terminal-green" aria-hidden="true">
                    <span class="text-terminal-amber">"$"</span> " cat ./contact.json"
                </p>
                <h2 class="m-0 text-2xl font-bold leading-[1.25] tracking-[-0.025em] text-terminal-text">{title}</h2>
                <p class="m-0 text-base leading-[1.65] text-terminal-muted [text-wrap:pretty]">{description}</p>
            </header>
            <div class="rounded-lg border border-terminal-border bg-terminal-surface p-5 max-md:p-4">
                <div class="grid grid-cols-3 gap-3 max-md:gap-2 max-compact:gap-[0.35rem]">
                    {items.into_iter().map(|item| {
                    let href = item.url().to_string();
                    let title = item.title().to_string();
                    let display_url = href.strip_prefix("mailto:").unwrap_or(&href).to_string();
                    let icon = item.icon().clone().map(|image| view! {
                        <ImageView image=image with_wrapper=false class="h-[1.1rem] w-[1.1rem] object-contain text-terminal-cyan" />
                    }.into_any()).unwrap_or_else(|| {
                        let mark = title.chars().take(2).collect::<String>().to_lowercase();
                        view! { <span class="h-[1.1rem] w-[1.1rem] font-jetbrains text-xs font-semibold leading-[1.1] text-terminal-cyan">{mark}</span> }.into_any()
                    });
                    let target = if href.starts_with("mailto:") { "_self" } else { "_blank" };
                    view! {
                        <a class="group flex min-w-0 flex-col items-start gap-[0.35rem] rounded-md border border-terminal-border bg-terminal-elevated p-3 text-inherit no-underline transition-[border-color,background-color] duration-[140ms] hover:border-terminal-green hover:bg-terminal-surface max-md:p-[0.55rem] max-compact:p-[0.45rem]" href=href target=target rel="noopener noreferrer">
                            {icon}
                            <span class="text-sm font-semibold text-terminal-text group-hover:text-terminal-green">{format!("{} →", title)}</span>
                            <span class="max-w-full overflow-hidden text-ellipsis whitespace-nowrap font-jetbrains text-xs leading-[1.4] text-terminal-muted">{display_url}</span>
                        </a>
                    }
                    }).collect_view()}
                </div>
            </div>
        </section>
    }
}
