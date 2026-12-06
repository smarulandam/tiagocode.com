use leptos::prelude::*;

use super::{AboutMeSection, FeaturedArticlesSection, HomepageSocialSection, ResumeSection};
use crate::application::domain::layout::MenuTree;
use crate::application::domain::portfolio::PortfolioSection;

#[component]
pub fn PortfolioSectionRenderer(
    sections: Vec<PortfolioSection>,
    social_menu: Option<MenuTree>,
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
    let _cv_document = about.map(|about| about.cv_document().clone());

    view! {
        <div class="flex flex-col gap-8 px-6 mx-auto w-full max-w-6xl font-instrument text-terminal-text max-md:gap-6 max-md:px-4">
            {about
                .map(|about| {
                    view! {
                        <AboutMeSection
                            subtitle=about.subtitle().to_string()
                            title=about.title().to_string()
                            text=about.text().to_string()
                            skills=about.skills().clone()
                            profile_picture=about.profile_picture().clone()
                            years_of_experience=*about.years_of_experience()
                        />
                    }
                })} <div class="grid gap-6 items-start grid-cols-[minmax(0,7fr)_minmax(0,5fr)] max-md:grid-cols-1">
                <div class="flex flex-col gap-6 min-w-0">
                    {blogs
                        .map(|blogs| {
                            view! {
                                <FeaturedArticlesSection
                                    title=blogs.title().to_string()
                                    text=blogs.text().to_string()
                                    articles=blogs.articles().clone()
                                />
                            }
                        })} <HomepageSocialSection items=social_items.clone() />
                </div>

                {resume
                    .map(|resume| {
                        view! {
                            <ResumeSection
                                title=resume.title().to_string()
                                text=resume.text().to_string()
                                education=resume.education().clone()
                                experience=resume.experience().clone()
                            />
                        }
                    })}
            </div>
        </div>
    }
}
