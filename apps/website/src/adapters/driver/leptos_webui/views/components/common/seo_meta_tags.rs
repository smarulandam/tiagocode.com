use leptos::prelude::*;
use leptos_meta::{Link, Meta, Title};

use crate::application::domain::common::MetaTags as PageMetaTags;

#[component]
pub fn SeoMetaTags(metatags: PageMetaTags) -> impl IntoView {
    let canonical_url = metatags.canonical_url().to_string();

    view! {
        <Link rel="canonical" href=canonical_url.clone() />
        <Title text=metatags.title().to_string() />
        <Meta name="description" content=metatags.description().to_string() />
        <Meta name="keywords" content=metatags.keywords().to_string() />
        <Meta name="robots" content=metatags.robots().to_string() />
        <Meta name="author" content="Santiago Marulanda Molina" />
        <Meta name="copyright" content="Santiago Marulanda Molina" />

        <Meta property="og:site_name" content=metatags.og_site_name().to_string() />
        <Meta property="og:type" content=metatags.og_type().to_string() />
        <Meta property="og:url" content=canonical_url />
        <Meta property="og:title" content=metatags.og_title().to_string() />
        <Meta property="og:description" content=metatags.og_description().to_string() />
        <Meta property="og:image" content=metatags.og_image().to_string() />
        <Meta property="og:locale" content=metatags.og_locale().clone() />
        {metatags.og_image_width().map(|width| view! {
            <Meta property="og:image:width" content=width.to_string() />
        })}
        {metatags.og_image_height().map(|height| view! {
            <Meta property="og:image:height" content=height.to_string() />
        })}
        {metatags.og_image_alt().as_ref().map(|alt| view! {
            <Meta property="og:image:alt" content=alt.clone() />
        })}

        <Meta name="twitter:creator" content=metatags.twitter_creator().to_string() />
        <Meta name="twitter:site" content=metatags.twitter_site().to_string() />
        <Meta name="twitter:card" content=metatags.twitter_card().to_string() />
        <Meta name="twitter:title" content=metatags.twitter_title().to_string() />
        <Meta name="twitter:description" content=metatags.twitter_description().to_string() />
        <Meta name="twitter:image" content=metatags.twitter_image().to_string() />
        <script type="application/ld+json" inner_html=metatags.structured_data().clone()></script>
    }
}
