use leptos::prelude::*;

use crate::t;

#[component]
pub fn PageLoadingSkeleton() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-3 pb-5 md:pb-6" role="status" aria-live="polite">
            <div class="flex items-center gap-2 font-jetbrains text-xs text-terminal-green">
                <span>"$"</span>
                <span class="text-terminal-muted">{t!("article_detail:loading")}</span>
            </div>
            <div class="h-5 w-2/5 animate-pulse rounded bg-terminal-elevated" aria-hidden="true"></div>
            <div class="h-3.5 w-4/5 animate-pulse rounded bg-terminal-surface" aria-hidden="true"></div>
            <div class="h-3.5 w-3/5 animate-pulse rounded bg-terminal-surface" aria-hidden="true"></div>
        </div>
    }
}
