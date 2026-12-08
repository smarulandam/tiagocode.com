use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_location;

use crate::i18n::Locale;
use crate::t;

#[component]
fn TerminalErrorContent(
    status: &'static str,
    code: &'static str,
    command: String,
    title: String,
    description: String,
    home_url: String,
    articles_url: String,
    articles_command: String,
) -> impl IntoView {
    view! {
        <section
            aria-labelledby="terminal-error-title"
            class="mx-auto flex w-full max-w-xl flex-col gap-5 rounded-lg border border-terminal-border bg-terminal-surface p-8 text-left text-terminal-text max-sm:p-5"
        >
            <div class="flex min-w-0 items-center justify-between gap-4 border-b border-terminal-border pb-3">
                <p class="m-0 min-w-0 truncate font-jetbrains text-xs leading-5 text-terminal-green">
                    <span class="text-terminal-amber">"santiago@dev"</span> ":" <span class="text-terminal-cyan">"~"</span> "$ " {command}
                </p>
                <span class="shrink-0 rounded-full border border-terminal-border bg-terminal-elevated px-2.5 py-0.5 font-jetbrains text-xs font-medium tabular-nums text-terminal-amber">
                    {format!("HTTP {status}")}
                </span>
            </div>

            <div class="flex flex-col gap-2">
                <span class="text-6xl font-bold leading-none tracking-tight tabular-nums text-terminal-amber">
                    {code}
                </span>
                <h1 id="terminal-error-title" class="m-0 mt-1 font-instrument text-2xl font-bold tracking-tight text-terminal-text">
                    {title}
                </h1>
                <p class="m-0 font-instrument text-sm leading-relaxed text-terminal-muted">
                    {description}
                </p>
            </div>

            <div class="flex flex-wrap items-center gap-3 pt-1">
                <A
                    href=home_url
                    attr:class="inline-flex items-center gap-1.5 rounded bg-terminal-green px-4 py-2 font-jetbrains text-xs font-medium text-terminal-bg no-underline transition-opacity hover:opacity-90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-terminal-cyan"
                >
                    "cd ./home"
                </A>
                <A
                    href=articles_url
                    attr:class="inline-flex items-center gap-1.5 rounded border border-terminal-border bg-terminal-elevated px-4 py-2 font-jetbrains text-xs font-medium text-terminal-text no-underline transition-colors hover:border-terminal-green hover:text-terminal-green focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-terminal-cyan"
                >
                    {articles_command}
                </A>
            </div>
        </section>
    }
}

#[component]
pub fn UnexpectedError() -> impl IntoView {
    let locale = use_context::<Locale>().expect("locale must be provided by SiteLayout");
    view! {
        <TerminalErrorContent
            status="500"
            code="500"
            command="./request".to_string()
            title=t!("home:error_title").to_string()
            description=t!("home:error_description").to_string()
            home_url=if locale == Locale::Spanish { "/es".to_string() } else { "/".to_string() }
            articles_url=t!("articles:articles_link").to_string()
            articles_command=format!("ls ./{}", t!("routes:articles_segment"))
        />
    }
}

#[component]
pub fn NotFoundError() -> impl IntoView {
    let locale = use_context::<Locale>().expect("locale must be provided by SiteLayout");
    let pathname = use_location().pathname.get_untracked();
    let pathname = pathname.strip_prefix("/es").unwrap_or(&pathname);
    view! {
        <TerminalErrorContent
            status="404"
            code="404"
            command=format!("cd .{pathname}")
            title=t!("home:not_found_title").to_string()
            description=t!("home:not_found_description").to_string()
            home_url=if locale == Locale::Spanish { "/es".to_string() } else { "/".to_string() }
            articles_url=t!("articles:articles_link").to_string()
            articles_command=format!("ls ./{}", t!("routes:articles_segment"))
        />
    }
}
