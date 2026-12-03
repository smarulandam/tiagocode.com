use derive_getters::Getters;
use serde::{Deserialize, Serialize};
use serde_aux::field_attributes::deserialize_number_from_string;

pub type Navigation = Vec<NavigationItem>;

#[derive(Debug, Serialize, Deserialize, Getters)]
pub struct NavigationItem {
    key: Option<String>,
    title: String,
    uri: String,
    absolute: String,
    relative: String,
    #[serde(deserialize_with = "deserialize_number_from_string")]
    weight: isize,
    uuid: Option<String>,
    enabled: bool,
    expanded: bool,
    external: bool,
    field_image: Option<NavigationImageField>,
}

#[derive(Serialize, Deserialize, Getters, Debug)]
pub struct NavigationImageField {
    field_media_image: Vec<NavigationImageMetadata>,
}

#[derive(Debug, Serialize, Deserialize, Getters)]
pub struct NavigationImageMetadata {
    target_uuid: String,
    target_type: String,
    url: String,
    alt: String,
    title: String,
    #[serde(deserialize_with = "deserialize_number_from_string")]
    width: u16,
    #[serde(deserialize_with = "deserialize_number_from_string")]
    height: u16,
}

#[cfg(test)]
mod tests {
    use super::NavigationImageMetadata;

    #[test]
    fn deserializes_image_metadata_with_numeric_target_id() {
        let payload = serde_json::json!({
            "target_id": 50,
            "target_uuid": "image-uuid",
            "target_type": "media",
            "url": "https://example.com/image.jpg",
            "alt": "Example",
            "title": "Example image",
            "width": 500,
            "height": 500
        });

        serde_json::from_value::<NavigationImageMetadata>(payload).unwrap();
    }
}
