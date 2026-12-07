use crate::adapters::driven::drupal_jsonapi::entities::{MetatagAttributesField, MetatagsField};
use crate::application::domain::common::{MetaTags, MetaTagsBuilder};

pub fn metatags_field_mapper(metatags: &Vec<MetatagsField>) -> MetaTags {
    let title = extract_metatag_content(metatags, "title").unwrap();
    let description =
        truncate_description(extract_metatag_content(metatags, "description").unwrap());
    let canonical_url = extract_metatag_content(metatags, "canonical").unwrap();
    let og_image = extract_metatag_content(metatags, "og:image:secure_url").unwrap();
    let twitter_card = extract_metatag_content(metatags, "twitter:card").unwrap();
    let structured_data = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "WebPage",
        "name": title,
        "description": description,
        "url": canonical_url,
    })
    .to_string()
    .replace('<', "\\u003c");

    MetaTagsBuilder::default()
        .title(title.try_into().unwrap())
        .description(description.try_into().unwrap())
        .keywords(
            extract_metatag_content(metatags, "keywords")
                .unwrap()
                .try_into()
                .unwrap(),
        )
        .canonical_url(canonical_url.try_into().unwrap())
        .robots(
            extract_metatag_content(metatags, "robots")
                .unwrap()
                .try_into()
                .unwrap(),
        )
        .og_type(
            extract_metatag_content(metatags, "og:type")
                .unwrap()
                .try_into()
                .unwrap(),
        )
        .og_site_name(
            extract_metatag_content(metatags, "og:site_name")
                .unwrap()
                .try_into()
                .unwrap(),
        )
        .og_title(
            extract_metatag_content(metatags, "og:title")
                .unwrap()
                .try_into()
                .unwrap(),
        )
        .og_description(
            truncate_description(extract_metatag_content(metatags, "og:description").unwrap())
                .try_into()
                .unwrap(),
        )
        .og_image(og_image.try_into().unwrap())
        .og_locale(
            extract_metatag_content(metatags, "og:locale")
                .map(str::to_owned)
                .unwrap_or_else(|| locale_from_canonical_url(canonical_url)),
        )
        .og_image_width(
            extract_metatag_content(metatags, "og:image:width")
                .and_then(|value| value.parse().ok()),
        )
        .og_image_height(
            extract_metatag_content(metatags, "og:image:height")
                .and_then(|value| value.parse().ok()),
        )
        .og_image_alt(extract_metatag_content(metatags, "og:image:alt").map(str::to_owned))
        .structured_data(structured_data)
        .og_url(
            extract_metatag_content(metatags, "shortlink")
                .unwrap()
                .try_into()
                .unwrap(),
        )
        .twitter_card(
            if twitter_card == "summary" && !og_image.is_empty() {
                "summary_large_image"
            } else {
                twitter_card
            }
            .try_into()
            .unwrap(),
        )
        .twitter_title(
            extract_metatag_content(metatags, "twitter:title")
                .unwrap()
                .try_into()
                .unwrap(),
        )
        .twitter_creator(
            extract_metatag_content(metatags, "twitter:creator")
                .or_else(|| extract_metatag_content(metatags, "twitter:site"))
                .unwrap()
                .try_into()
                .unwrap(),
        )
        .twitter_description(
            truncate_description(extract_metatag_content(metatags, "twitter:description").unwrap())
                .try_into()
                .unwrap(),
        )
        .twitter_image(
            extract_metatag_content(metatags, "og:image:secure_url")
                .unwrap()
                .try_into()
                .unwrap(),
        )
        .twitter_site(
            extract_metatag_content(metatags, "twitter:site")
                .unwrap()
                .try_into()
                .unwrap(),
        )
        .build()
        .unwrap()
}

fn truncate_description(value: &str) -> String {
    let mut chars = value.chars();
    let mut description: String = chars.by_ref().take(160).collect();

    if chars.next().is_some() {
        let boundary = description
            .rfind(char::is_whitespace)
            .unwrap_or(description.len());
        description.truncate(boundary);
        description = description.trim_end().to_owned();
        description.push('…');
    }

    description
}

fn locale_from_canonical_url(canonical_url: &str) -> String {
    if canonical_url.contains("/es/") || canonical_url.ends_with("/es") {
        "es_ES".to_owned()
    } else {
        "en_US".to_owned()
    }
}

fn extract_metatag_content<'a>(metatags: &'a Vec<MetatagsField>, key: &str) -> Option<&'a str> {
    metatags
        .iter()
        .find_map(|metatag| match &metatag.attributes() {
            MetatagAttributesField::Named { name, content } if name == key => {
                Some(content.as_str())
            }
            MetatagAttributesField::Property { property, content } if property == key => {
                Some(content.as_str())
            }
            MetatagAttributesField::Link { rel, href } if rel == key => Some(href.as_str()),
            _ => None,
        })
}

#[cfg(test)]
mod tests {
    use super::metatags_field_mapper;
    use crate::adapters::driven::drupal_jsonapi::entities::MetatagsField;

    fn property(key: &str, content: &str) -> MetatagsField {
        serde_json::from_value(serde_json::json!({
            "tag": "meta",
            "attributes": { "property": key, "content": content }
        }))
        .unwrap()
    }

    fn metatags_fixture() -> Vec<MetatagsField> {
        vec![
            property("title", "Article title"),
            property("description", &"A useful description. ".repeat(12)),
            property("keywords", "rust, shell"),
            property("canonical", "https://example.com/es/articulos/example"),
            property("robots", "index, follow"),
            property("og:type", "article"),
            property("og:site_name", "Example"),
            property("og:title", "Article title"),
            property("og:description", "An Open Graph description"),
            property("shortlink", "https://example.com/es/articulos/example"),
            property("og:image:secure_url", "https://example.com/share.jpg"),
            property("og:locale", "es_ES"),
            property("og:image:width", "1200"),
            property("og:image:height", "630"),
            property("og:image:alt", "A terminal showing shell commands"),
            property("twitter:card", "summary"),
            property("twitter:title", "Article title"),
            property("twitter:description", "An X description"),
            property("twitter:site", "@publisher"),
            property("twitter:creator", "@author"),
        ]
    }

    #[test]
    fn parses_optional_social_image_and_locale_metadata_from_api_tags() {
        let metatags = metatags_field_mapper(&metatags_fixture());

        assert_eq!(metatags.og_locale(), "es_ES");
        assert_eq!(metatags.og_image_width(), &Some(1200));
        assert_eq!(metatags.og_image_height(), &Some(630));
        assert_eq!(
            metatags.og_image_alt().as_deref(),
            Some("A terminal showing shell commands")
        );
        assert_eq!(metatags.twitter_site().as_str(), "@publisher");
        assert_eq!(metatags.twitter_creator().as_str(), "@author");
    }

    #[test]
    fn normalizes_api_descriptions_and_large_image_card_during_mapping() {
        let metatags = metatags_field_mapper(&metatags_fixture());

        assert!(metatags.description().as_str().chars().count() <= 160);
        assert_eq!(metatags.twitter_card().as_str(), "summary_large_image");
    }

    #[test]
    fn builds_structured_data_from_api_title_description_and_canonical_url() {
        let metatags = metatags_field_mapper(&metatags_fixture());
        let structured_data: serde_json::Value =
            serde_json::from_str(metatags.structured_data()).unwrap();

        assert_eq!(structured_data["@context"], "https://schema.org");
        assert_eq!(structured_data["@type"], "WebPage");
        assert_eq!(structured_data["name"], "Article title");
        assert_eq!(
            structured_data["description"],
            metatags.description().as_str()
        );
        assert_eq!(
            structured_data["url"],
            "https://example.com/es/articulos/example"
        );
    }
}
