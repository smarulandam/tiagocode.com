use leptos::prelude::expect_context;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum Locale {
    English,
    Spanish,
}

impl Locale {
    pub fn from_code(code: &str) -> Self {
        if code == "es" {
            Self::Spanish
        } else {
            Self::English
        }
    }

    pub const fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Spanish => "es",
        }
    }
}

pub fn current_locale() -> &'static str {
    expect_context::<Locale>().code()
}

#[macro_export]
macro_rules! t {
    ($key:literal, locale = $locale:expr) => {
        ::rust_i18n::t!($key, locale = $locale)
    };
    ($key:literal, locale = $locale:expr, $($args:tt)+) => {
        ::rust_i18n::t!($key, locale = $locale, $($args)+)
    };
    ($key:literal) => {
        ::rust_i18n::t!($key, locale = $crate::i18n::current_locale())
    };
    ($key:literal, $($args:tt)+) => {
        ::rust_i18n::t!(
            $key,
            locale = $crate::i18n::current_locale(),
            $($args)+
        )
    };
}

#[cfg(test)]
mod tests {
    use super::Locale;

    macro_rules! assert_translation {
        ($key:literal, $english:literal, $spanish:literal) => {
            assert_eq!(rust_i18n::t!($key, locale = "en"), $english);
            assert_eq!(rust_i18n::t!($key, locale = "es"), $spanish);
        };
    }

    #[test]
    fn maps_supported_language_codes_and_defaults_to_english() {
        assert_eq!(Locale::from_code("es"), Locale::Spanish);
        assert_eq!(Locale::from_code("en"), Locale::English);
        assert_eq!(Locale::from_code("unknown"), Locale::English);
    }

    #[test]
    fn translates_with_an_explicit_locale_without_context() {
        assert_eq!(crate::t!("routes:articles_segment", locale = "es"), "articulos");
    }

    #[test]
    fn loads_translations_for_both_locales() {
        assert_eq!(
            rust_i18n::t!("home:read_article_link", locale = "en"),
            "Read →"
        );
        assert_eq!(
            rust_i18n::t!("home:read_article_link", locale = "es"),
            "Leer →"
        );
        assert_eq!(
            rust_i18n::t!("articles:articles_link", locale = "en"),
            "/articles"
        );
        assert_eq!(
            rust_i18n::t!("articles:articles_link", locale = "es"),
            "/es/articulos"
        );
        assert_eq!(
            rust_i18n::t!("article_detail:back_to_articles_link", locale = "en"),
            "← cd ../articles"
        );
        assert_eq!(
            rust_i18n::t!("article_detail:back_to_articles_link", locale = "es"),
            "← cd ../artículos"
        );
        assert_eq!(
            rust_i18n::t!("article_detail:reading_time", locale = "en", minutes = 4),
            "reading_time: ~4 min"
        );
        assert_eq!(
            rust_i18n::t!("home:whoami_command", locale = "en"),
            "whoami"
        );
        assert_eq!(
            rust_i18n::t!("home:whoami_command", locale = "es"),
            "quiénsoy"
        );
        assert_eq!(
            rust_i18n::t!("home:years_of_experience", locale = "es", years = 5),
            "5+ años de experiencia"
        );
        assert_eq!(
            rust_i18n::t!("home:years_of_experience", locale = "en", years = 5),
            "5+ years of experience"
        );
        assert_eq!(rust_i18n::t!("home:articles_file", locale = "en"), "articles.md");
        assert_eq!(rust_i18n::t!("home:articles_file", locale = "es"), "artículos.md");
        assert_eq!(rust_i18n::t!("home:resume_file", locale = "en"), "resume.md");
        assert_eq!(rust_i18n::t!("home:resume_file", locale = "es"), "currículum.md");
        assert_eq!(rust_i18n::t!("home:education_file", locale = "en"), "education.md");
        assert_eq!(rust_i18n::t!("home:education_file", locale = "es"), "educación.md");
    }

    #[test]
    fn loads_translations_for_hardcoded_component_copy() {
        assert_translation!("home:about_link", "About Me", "Sobre mí");
        assert_translation!("home:blog_link", "Tech Blog", "Blog técnico");
        assert_translation!("home:resume_link", "Resume", "Currículum");
        assert_translation!("home:projects_link", "Projects", "Proyectos");
        assert_translation!("home:quick_links", "quick links", "enlaces rápidos");
        assert_translation!("home:skills", "Skills", "Habilidades");
        assert_translation!(
            "home:footer_credit",
            "Made with love by Santiago Marulanda · tiagocode.dev",
            "Hecho con cariño por Santiago Marulanda · tiagocode.dev"
        );
        assert_translation!(
            "home:primary_navigation",
            "Primary navigation",
            "Navegación principal"
        );
        assert_translation!("home:site_sections", "Site sections", "Secciones del sitio");
        assert_translation!(
            "home:footer_navigation",
            "Footer navigation",
            "Navegación del pie de página"
        );
        assert_translation!("home:change_language", "Change language", "Cambiar idioma");
        assert_translation!(
            "home:language_options",
            "Language options",
            "Opciones de idioma"
        );
        assert_translation!("home:active", "Active", "Activo");
        assert_translation!("home:english", "English", "Inglés");
        assert_translation!("home:spanish", "Spanish", "Español");
        assert_translation!(
            "home:site_logo_alt",
            "Tiagocode Logo",
            "Logotipo de Tiagocode"
        );
        assert_translation!("routes:articles_segment", "articles", "articulos");
        assert_translation!(
            "home:error_title",
            "Oops! Something went wrong",
            "¡Vaya! Se produjo un error"
        );
        assert_translation!(
            "home:error_description",
            "An unexpected error occurred. Please try again later or go back to the homepage.",
            "Ocurrió un error inesperado. Inténtalo de nuevo más tarde o vuelve a la página de inicio."
        );
        assert_translation!("home:home_link", "Go Home", "Ir al inicio");
        assert_translation!(
            "home:not_found_title",
            "Oops! Page Not Found",
            "¡Vaya! Página no encontrada"
        );
        assert_translation!(
            "home:not_found_description",
            "The page you're looking for doesn't exist or has been moved.",
            "La página que buscas no existe o se ha movido."
        );
        assert_translation!(
            "home:not_found_fallback",
            "Page not found.",
            "Página no encontrada."
        );
        assert_translation!(
            "home:missing_section",
            "Missing section",
            "Sección no disponible"
        );
        assert_translation!(
            "articles:section_aria_label",
            "Articles header and categories",
            "Encabezado y categorías de artículos"
        );
        assert_translation!(
            "articles:list_aria_label",
            "Articles list",
            "Lista de artículos"
        );
        assert_translation!("article_detail:loading", "Loading...", "Cargando...");
        assert_translation!(
            "article_detail:toc_aria_label",
            "Article table of contents",
            "Tabla de contenidos del artículo"
        );
        assert_translation!(
            "article_detail:author_avatar_alt",
            "Santiago Marulanda avatar",
            "Avatar de Santiago Marulanda"
        );
        assert_translation!(
            "article_detail:image_preview",
            "Image preview",
            "Vista previa de imagen"
        );
        assert_eq!(
            rust_i18n::t!(
                "article_detail:image_count",
                locale = "en",
                current = 2,
                total = 4
            ),
            "Image 2 of 4"
        );
        assert_eq!(
            rust_i18n::t!(
                "article_detail:image_count",
                locale = "es",
                current = 2,
                total = 4
            ),
            "Imagen 2 de 4"
        );
        assert_translation!(
            "article_detail:first_slide",
            "First slide",
            "Primera diapositiva"
        );
        assert_translation!(
            "article_detail:last_slide",
            "Last slide",
            "Última diapositiva"
        );
        assert_translation!("article_detail:carousel", "carousel", "carrusel");
        assert_translation!("article_detail:slide", "slide", "diapositiva");
        assert_translation!(
            "article_detail:select_slide",
            "Select a slide to show",
            "Selecciona una diapositiva para ver"
        );
        assert_translation!(
            "article_detail:start_autoplay",
            "Start autoplay",
            "Iniciar reproducción automática"
        );
        assert_translation!(
            "article_detail:pause_autoplay",
            "Pause autoplay",
            "Pausar reproducción automática"
        );
        assert_eq!(
            rust_i18n::t!("article_detail:go_to_page", locale = "en", page = "%s"),
            "Go to page %s"
        );
        assert_eq!(
            rust_i18n::t!("article_detail:go_to_page", locale = "es", page = "%s"),
            "Ir a la página %s"
        );
        assert_eq!(
            rust_i18n::t!(
                "article_detail:slide_label",
                locale = "en",
                current = "%s",
                total = "%s"
            ),
            "%s of %s"
        );
        assert_eq!(
            rust_i18n::t!(
                "article_detail:slide_label",
                locale = "es",
                current = "%s",
                total = "%s"
            ),
            "%s de %s"
        );
    }

    #[test]
    fn interpolates_values_in_translations() {
        assert_eq!(
            rust_i18n::t!(
                "home:featured_articles_total",
                locale = "es",
                count = 2
            ),
            "total 2 artículos"
        );
    }
}
