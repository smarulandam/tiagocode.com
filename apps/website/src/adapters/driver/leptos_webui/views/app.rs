use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Link, Meta};
use leptos_router::components::{ParentRoute, Redirect, Route, Router, Routes};
use leptos_router::{path, SsrMode, WildcardSegment};

use crate::adapters::driver::leptos_webui::views::layouts::SiteLayout;
use crate::adapters::driver::leptos_webui::views::pages::{
    BlogDetailPage, BlogListPage, NotFoundPage, PortfolioPage,
};
use crate::i18n::Locale;
use crate::t;

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();
    let is_routing = RwSignal::new(false);
    provide_context(is_routing);
    let set_is_routing = SignalSetter::map(move |is_pending| is_routing.set(is_pending));

    view! {
        <Link rel="icon" href="/favicon.ico" />
        <Meta name="theme-color" content="#fdf6e3" />
        <Router set_is_routing=set_is_routing>
            <Routes fallback=move || t!("home:not_found_fallback")>
                <ParentRoute path=path!("es") view=|| view! { <SiteLayout locale=Locale::Spanish/> }>
                    <Route path=path!("portafolio/santiago-marulanda") view=|| view! { <Redirect path="/es" /> } />
                    <Route ssr=SsrMode::Async path=path!("") view=PortfolioPage />
                    <Route ssr=SsrMode::Async path=path!("articulos") view=BlogListPage/>
                    <Route ssr=SsrMode::Async path=path!("articulos/:category") view=BlogListPage/>
                    <Route ssr=SsrMode::Async path=path!("articulos/:category/:slug") view=BlogDetailPage/>
                    <Route path=WildcardSegment("any") view=NotFoundPage/>
                </ParentRoute>
                <ParentRoute path=path!("") view=|| view! { <SiteLayout locale=Locale::English/> }>
                    <Route path=path!("portfolio/santiago-marulanda") view=|| view! { <Redirect path="/" /> } />
                    <Route ssr=SsrMode::Async path=path!("") view=PortfolioPage />
                    <Route ssr=SsrMode::Async path=path!("en") view=PortfolioPage />
                    <Route ssr=SsrMode::Async path=path!("articles") view=BlogListPage/>
                    <Route ssr=SsrMode::Async path=path!("articles/:category") view=BlogListPage/>
                    <Route ssr=SsrMode::Async path=path!("articles/:category/:slug") view=BlogDetailPage/>
                    <Route ssr=SsrMode::Async path=path!("en/articles") view=BlogListPage/>
                    <Route path=WildcardSegment("any") view=NotFoundPage/>
                </ParentRoute>
            </Routes>
        </Router>
    }
}
