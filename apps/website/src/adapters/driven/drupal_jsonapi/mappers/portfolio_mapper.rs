use voca_rs::strip::strip_tags;

use crate::adapters::driven::drupal_jsonapi::entities::ContentTimelineItemParagraph;
use crate::adapters::driven::drupal_jsonapi::entities::{ContentField, DocumentField, LinkField};
use crate::adapters::driven::drupal_jsonapi::entities::{ImageField, PortfolioNode};
use crate::adapters::driven::drupal_jsonapi::mappers::metatags_field_mapper;
use crate::application::domain::common::{Document, DocumentBuilder, Image, ImageBuilder};
use crate::application::domain::common::{Link, LinkBuilder, Project, ProjectBuilder};
use crate::application::domain::common::{Timeline, TimelineBuilder};
use crate::application::domain::common::{TimelineItem, TimelineItemBuilder};
use crate::application::domain::core::{AppError, Result};
use crate::application::domain::portfolio::{AboutMeBuilder, BlogsBuilder};
use crate::application::domain::portfolio::{Portfolio, PortfolioBuilder, PortfolioSection};
use crate::application::domain::portfolio::{ProjectsBuilder, ResumeBuilder};
use crate::application::value_objects::Url;

/// Trait for converting external data into a `Portfolio` domain entity.
/// Ensures separation between external data sources and core domain logic.
///
/// # Associated Types
/// - `Input`: The external data type to be transformed into a `Portfolio`.
pub trait ExternalPortfolioAdapter {
    type Input;

    /// Converts external data into a `Portfolio`.
    ///
    /// # Arguments
    /// * `input` - The external data to be transformed into a `Portfolio`.
    ///
    /// # Returns
    /// * `ApplicationResult<Portfolio>` - The result of the transformation.
    fn adapt(&self, input: Self::Input) -> Result<Portfolio>;
}

#[derive(Default)]
pub struct PortfolioNodeMapper;

impl ExternalPortfolioAdapter for PortfolioNodeMapper {
    type Input = PortfolioNode;

    fn adapt(&self, input: Self::Input) -> Result<Portfolio> {
        Ok(portfolio_node_mapper(input)?)
    }
}

fn portfolio_node_mapper(node: PortfolioNode) -> Result<Portfolio> {
    PortfolioBuilder::default()
        .id(node.id().to_string().try_into()?)
        .status(node.status().clone().into())
        .title(node.title().to_string().try_into()?)
        .created_at(node.created_at().to_string().try_into()?)
        .sections(node.content().iter().map(content_elements_mapper).collect())
        .metatags(metatags_field_mapper(node.metatags()))
        .build()
        .map_err(|e| AppError::unexpected(e))
}

fn content_elements_mapper(content: &ContentField) -> PortfolioSection {
    match content {
        ContentField::PortfolioAboutMeParagraph(_) => about_me_paragraph_mapper(&content),
        ContentField::PortfolioResumeParagraph(_) => resume_paragraph_mapper(&content),
        ContentField::PortfolioProjectsParagraph(_) => projects_paragraph_mapper(&content),
        ContentField::PortfolioArticlesParagraph(_) => blog_paragraph_mapper(&content),
        _ => PortfolioSection::Unknown,
    }
}

fn blog_paragraph_mapper(p: &ContentField) -> PortfolioSection {
    if let ContentField::PortfolioArticlesParagraph(p) = p {
        return PortfolioSection::Blogs(
            BlogsBuilder::default()
                .id(p.id().to_string().try_into().unwrap())
                .title(strip_tags(p.title()).try_into().unwrap())
                .subtitle(strip_tags(p.subtitle()).try_into().unwrap())
                .text(strip_tags(p.text()).try_into().unwrap())
                .articles(vec![]) // empty at the beginning, will be filled later
                .build()
                .unwrap(),
        );
    }
    PortfolioSection::Unknown
}

fn about_me_paragraph_mapper(p: &ContentField) -> PortfolioSection {
    if let ContentField::PortfolioAboutMeParagraph(p) = p {
        return PortfolioSection::AboutMe(
            AboutMeBuilder::default()
                .id(p.id().to_string().try_into().unwrap())
                .title(strip_tags(p.title()).try_into().unwrap())
                .subtitle(strip_tags(p.subtitle()).try_into().unwrap())
                .text(strip_tags(p.text()).try_into().unwrap())
                .skills(p.text_list().to_vec())
                .years_of_experience(p.years_of_experience().clone())
                .profile_picture(image_field_mapper(p.image()))
                .cv_document(document_field_mapper(p.document()))
                .build()
                .unwrap(),
        );
    }
    PortfolioSection::Unknown
}

fn resume_paragraph_mapper(p: &ContentField) -> PortfolioSection {
    if let ContentField::PortfolioResumeParagraph(p) = p {
        let education = p
            .items()
            .iter()
            .nth(0)
            .map(timeline_paragraph_mapper)
            .unwrap();

        let experience = p
            .items()
            .iter()
            .nth(1)
            .map(timeline_paragraph_mapper)
            .unwrap();

        return PortfolioSection::Resume(
            ResumeBuilder::default()
                .id(p.id().to_string().try_into().unwrap())
                .title(strip_tags(p.title()).try_into().unwrap())
                .subtitle(strip_tags(p.subtitle()).try_into().unwrap())
                .text(strip_tags(p.text()).try_into().unwrap())
                .education(education)
                .experience(experience)
                .build()
                .unwrap(),
        );
    }
    PortfolioSection::Unknown
}

fn projects_paragraph_mapper(p: &ContentField) -> PortfolioSection {
    if let ContentField::PortfolioProjectsParagraph(p) = p {
        let projects = p
            .items()
            .iter()
            .map(project_item_paragraph_mapper)
            .collect();

        return PortfolioSection::Projects(
            ProjectsBuilder::default()
                .id(p.id().to_string().try_into().unwrap())
                .title(strip_tags(p.title()).try_into().unwrap())
                .subtitle(strip_tags(p.subtitle()).try_into().unwrap())
                .text(strip_tags(p.text()).try_into().unwrap())
                .projects(projects)
                .build()
                .unwrap(),
        );
    }
    PortfolioSection::Unknown
}

fn image_field_mapper(p: &ImageField) -> Image {
    let url = p
        .media_image()
        .image_style_uri()
        .medium_500x500()
        .to_string()
        .try_into()
        .unwrap();

    ImageBuilder::default()
        .id(p.id().to_string().try_into().unwrap())
        .title(p.media_image().meta().alt().to_string().try_into().unwrap())
        .alt(p.media_image().meta().alt().to_string().try_into().unwrap())
        .height(p.media_image().meta().height().clone())
        .width(p.media_image().meta().width().clone())
        .url(url)
        .url_high_resolution(None::<Url>)
        .build()
        .unwrap()
}

fn document_field_mapper(p: &DocumentField) -> Document {
    let url = p
        .media_document()
        .uri()
        .url()
        .to_string()
        .try_into()
        .unwrap();

    let mimetype = p
        .media_document()
        .mime_type()
        .to_string()
        .try_into()
        .unwrap();

    DocumentBuilder::default()
        .id(p.id().to_string().try_into().unwrap())
        .url(url)
        .mime(mimetype)
        .build()
        .unwrap()
}

fn link_field_mapper(p: &LinkField) -> Link {
    LinkBuilder::default()
        .url(p.uri().to_string().try_into().unwrap())
        .title(p.title().clone())
        .options(vec![])
        .build()
        .unwrap()
}

fn timeline_paragraph_mapper(s: &ContentField) -> Timeline {
    if let ContentField::ContentTimelineParagraph(p) = s {
        return TimelineBuilder::default()
            .id(p.id().to_string().try_into().unwrap())
            .items(
                p.items()
                    .iter()
                    .map(timeline_item_paragraph_mapper)
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap(),
            )
            .build()
            .unwrap();
    }
    TimelineBuilder::default().build().unwrap()
}

fn timeline_item_paragraph_mapper(s: &ContentTimelineItemParagraph) -> TimelineItem {
    TimelineItemBuilder::default()
        .id(s.id().to_string().try_into().unwrap())
        .date(s.date4human().to_string().try_into().unwrap())
        .title(s.title().to_string().try_into().unwrap())
        .subtitle(s.subtitle().to_string().try_into().unwrap())
        .link(s.link().as_ref().map(link_field_mapper))
        .text(s.text().clone())
        .build()
        .unwrap()
}

fn project_item_paragraph_mapper(s: &ContentField) -> Project {
    if let ContentField::ContentProjectParagraph(p) = s {
        let link = link_field_mapper(p.link());

        return ProjectBuilder::default()
            .id(p.id().to_string().try_into().unwrap())
            .title(strip_tags(p.title()).try_into().unwrap())
            .text(strip_tags(p.text().clone().unwrap_or_default().as_str()))
            .link(link)
            .image(image_field_mapper(p.media()))
            .build()
            .unwrap();
    }
    ProjectBuilder::default().build().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_optional_timeline_item_link() {
        let linked_item: ContentTimelineItemParagraph = serde_json::from_value(serde_json::json!({
            "id": "00000000-0000-0000-0000-000000000001",
            "date_human_readable": "2020 - Present",
            "link": {
                "uri": "https://example.com",
                "resolvable_uri": "https://example.com",
                "title": "",
                "options": []
            },
            "subtitle": "Example Company",
            "text": null,
            "title": "Example Role"
        }))
        .unwrap();
        let unlinked_item: ContentTimelineItemParagraph =
            serde_json::from_value(serde_json::json!({
                "id": "00000000-0000-0000-0000-000000000002",
                "date_human_readable": "2018 - 2020",
                "link": null,
                "subtitle": "Another Example Company",
                "text": null,
                "title": "Another Example Role"
            }))
            .unwrap();

        let mapped_linked_item = timeline_item_paragraph_mapper(&linked_item);
        let mapped_unlinked_item = timeline_item_paragraph_mapper(&unlinked_item);

        assert_eq!(
            mapped_linked_item.link().as_ref().unwrap().url().as_str(),
            "https://example.com"
        );
        assert!(mapped_unlinked_item.link().is_none());
    }
}
