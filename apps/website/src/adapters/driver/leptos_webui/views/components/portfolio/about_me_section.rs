use leptos::prelude::*;

use crate::adapters::driver::leptos_webui::views::components::common::ImageView;
use crate::application::domain::common::Image;
use crate::t;

#[component]
pub fn AboutMeSection(
    subtitle: String,
    title: String,
    text: String,
    skills: Vec<String>,
    profile_picture: Image,
    years_of_experience: u8,
) -> impl IntoView {
    view! {
        <section id="about" aria-labelledby="home-title" class="flex flex-col gap-5 rounded-lg border border-terminal-border bg-terminal-surface p-6 max-md:gap-4 max-md:p-4">
            <div class="flex items-center justify-between gap-4 border-b border-terminal-border pb-[0.8rem] font-jetbrains text-xs leading-[1.5] text-terminal-green max-md:items-start" aria-hidden="true">
                <p>
                    <span class="text-terminal-amber">"santiago@dev"</span>
                    ":"
                    <span class="text-terminal-cyan">"~"</span>
                    {format!(
                        " $ {} --{}",
                        t!("home:whoami_command"),
                        subtitle.to_lowercase().replace(' ', "-")
                    )}
                </p>
                <span class="flex-none rounded-full bg-terminal-green-dim px-[0.6rem] py-[0.3rem] font-instrument text-xs font-medium leading-[1.4] text-terminal-green max-md:max-w-[9.5rem] max-md:text-right">
                    {t!("home:years_of_experience", years = years_of_experience)}
                </span>
            </div>

            <div class="flex items-center justify-between gap-10 max-md:flex-col-reverse max-md:items-center max-md:gap-4">
                <div class="flex min-w-0 flex-1 flex-col gap-3 max-md:w-full max-md:gap-[0.55rem]">
                    <h1 id="home-title" class="m-0 text-3xl font-bold leading-[1.15] tracking-[-0.035em] text-terminal-text [text-wrap:balance] max-md:text-2xl">{format!("Santiago Marulanda — {title}")}</h1>
                    <p class="m-0 text-base leading-[1.65] text-terminal-muted [text-wrap:pretty]">{text}</p>
                    <div class="mt-[0.35rem] flex flex-wrap gap-[0.4rem]" aria-label=t!("home:skills")>
                        {skills.into_iter().map(|skill| view! { <span class="rounded border border-terminal-border bg-terminal-elevated px-2 py-[0.2rem] text-xs leading-[1.4] text-terminal-text">{skill}</span> }).collect_view()}
                    </div>
                </div>

                <div class="h-44 w-44 flex-[0_0_11rem] overflow-hidden rounded-full border-2 border-terminal-border shadow-[0_0_0_0.35rem_var(--color-terminal-elevated)] max-md:size-52 max-md:flex-none">
                    <ImageView
                        image=profile_picture
                        with_wrapper=false
                        class="block h-full w-full scale-[1.12] object-cover"
                        loading=Some("eager")
                        decoding=Some("async")
                        fetchpriority=Some("high")
                    />
                </div>
            </div>

            <div class="flex flex-wrap items-center gap-[0.4rem] border-t border-terminal-border pt-[0.85rem] font-jetbrains text-xs leading-[1.5] max-md:hidden" aria-hidden="true">
                <span class="text-terminal-green">"$"</span>
                <span class="mr-auto text-terminal-muted max-md:basis-32">{t!("home:quick_links")}</span>
                <span class="rounded border border-terminal-border bg-terminal-elevated px-[0.45rem] py-[0.15rem] text-xs text-terminal-muted">{format!("ls -la ./{}", t!("home:articles_file"))}</span>
                <span class="rounded border border-terminal-border bg-terminal-elevated px-[0.45rem] py-[0.15rem] text-xs text-terminal-muted">{format!("cat ./{}", t!("home:resume_file"))}</span>
                <span class="rounded border border-terminal-border bg-terminal-elevated px-[0.45rem] py-[0.15rem] text-xs text-terminal-muted">{format!("cat ./{}", t!("home:education_file"))}</span>
            </div>
        </section>
    }
}
