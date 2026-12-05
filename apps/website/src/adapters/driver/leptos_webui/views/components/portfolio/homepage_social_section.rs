use leptos::prelude::*;

use crate::adapters::driver::leptos_webui::views::components::common::ImageView;
use crate::application::domain::layout::MenuItem;
use crate::t;

#[component]
pub fn HomepageSocialSection(items: Vec<MenuItem>) -> impl IntoView {
    view! {
        <section id="connect" class="flex min-w-0 flex-col gap-4">
            <header class="flex flex-col gap-[0.4rem]">
                <p class="m-0 font-jetbrains text-xs font-semibold leading-[1.5] text-terminal-green" aria-hidden="true">
                    <span class="text-terminal-amber">"$"</span> " cat ./contact.json"
                </p>
                <h2 class="m-0 text-2xl font-bold leading-[1.25] tracking-[-0.025em] text-terminal-text">{t!("home:connect_title")}</h2>
                <p class="m-0 text-base leading-[1.65] text-terminal-muted [text-wrap:pretty]">{t!("home:connect_description")}</p>
            </header>
            <div class="rounded-lg border border-terminal-border bg-terminal-surface p-5 max-md:p-4">
                <div class="grid grid-cols-3 gap-3 max-md:gap-2 max-compact:gap-[0.35rem]">
                    {items.into_iter().map(|item| {
                        let href = item.url().to_string();
                        let title = item.title().to_string();
                        let display_url = href.strip_prefix("mailto:").unwrap_or(&href).to_string();
                        let icon = item.icon().clone().map(|image| view! {
                            <ImageView image=image with_wrapper=false class="h-[1.1rem] w-[1.1rem] object-contain text-terminal-cyan" />
                        }.into_any()).unwrap_or_else(|| {
                            let mark = title.chars().take(2).collect::<String>().to_lowercase();
                            view! { <span class="h-[1.1rem] w-[1.1rem] font-jetbrains text-xs font-semibold leading-[1.1] text-terminal-cyan">{mark}</span> }.into_any()
                        });
                        let target = if href.starts_with("mailto:") { "_self" } else { "_blank" };
                        view! {
                            <a class="group flex min-w-0 flex-col items-start gap-[0.35rem] rounded-md border border-terminal-border bg-terminal-elevated p-3 text-inherit no-underline transition-[border-color,background-color] duration-[140ms] hover:border-terminal-green hover:bg-terminal-surface max-md:p-[0.55rem] max-compact:p-[0.45rem]" href=href target=target rel="noopener noreferrer">
                                {icon}
                                <span class="text-sm font-semibold text-terminal-text group-hover:text-terminal-green">{format!("{} →", title)}</span>
                                <span class="max-w-full overflow-hidden text-ellipsis whitespace-nowrap font-jetbrains text-xs leading-[1.4] text-terminal-muted">{display_url}</span>
                            </a>
                        }
                    }).collect_view()}
                </div>
            </div>
        </section>
    }
}
