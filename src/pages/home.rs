use crate::animations::scroll;
use crate::animations::transitions::{init_counters, init_reveals, init_watch_progress};
use crate::animations::{set_timeout, window};
use crate::app::AppState;
use crate::components::about::About;
use crate::components::achievements::Achievements;
use crate::components::continue_watching::ContinueWatching;
use crate::components::final_cta::FinalCta;
use crate::components::hero::Hero;
use crate::components::leetcode::LeetCode;
use crate::components::navbar::Navbar;
use crate::components::originals::Originals;
use crate::components::resume_section::ResumeSection;
use crate::components::seasons::Seasons;
use crate::components::constellation::Skills;
use crate::components::top_picks::TopPicks;
use crate::data::viewer_profile;
use leptos::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

#[component]
pub fn Home(state: AppState) -> impl IntoView {
    // Reveals + watch progress trackers are re-armed when the section order
    // changes (profile switch).
    let trackers: Rc<RefCell<Vec<crate::animations::Cleanup>>> = Rc::new(RefCell::new(Vec::new()));
    let t1 = trackers.clone();
    Effect::new(move |_| {
        let pid = state.profile_id.get();
        let mut ids = viewer_profile(&pid).order.clone();
        ids.push("leetcode".to_string());
        let t2 = t1.clone();
        set_timeout(80, move || {
            let mut list = t2.borrow_mut();
            list.clear();
            list.push(init_reveals());
            list.push(init_watch_progress(ids));
            list.push(init_counters());
        });
    });
    let t3 = trackers.clone();
    crate::animations::keep_until_cleanup(move || {
        t3.borrow_mut().clear();
    });

    // Deep links such as /#contact or /#skills scroll on load.
    Effect::new(move |_| {
        let hash = window().location().hash().unwrap_or_default();
        let id = hash.trim_start_matches('#').to_string();
        if !id.is_empty() {
            set_timeout(160, move || {
                if id == "home" || id == "top" {
                    scroll::scroll_to_top(false);
                } else {
                    scroll::scroll_to_id(&id, -64.0, false);
                }
            });
        }
    });

    view! {
        <div class="home">
            <Navbar state=state/>
            <main>
                <Hero state=state/>
                <ContinueWatching state=state/>
                {move || {
                    let pid = state.profile_id.get();
                    viewer_profile(&pid)
                        .order
                        .iter()
                        .map(|id| {
                            let is_originals = id == "originals";
                            view! {
                                <section
                                    id=id.clone()
                                    class=if is_originals { "scene scene-tight" } else { "scene reveal" }
                                >
                                    {render_section(id, state)}
                                </section>
                            }
                        })
                        .collect_view()
                }}
                <section id="leetcode" class="scene reveal">
                    <LeetCode/>
                </section>
            </main>
            <FinalCta state=state/>
        </div>
    }
}

fn render_section(id: &str, state: AppState) -> AnyView {
    match id {
        "about" => view! { <About/> }.into_any(),
        "journey" => view! { <Seasons/> }.into_any(),
        "originals" => view! { <Originals state=state/> }.into_any(),
        "picks" => view! { <TopPicks/> }.into_any(),
        "skills" => view! { <Skills/> }.into_any(),
        "moments" => view! { <Achievements/> }.into_any(),
        "story" => view! { <ResumeSection state=state/> }.into_any(),
        _ => ().into_any(),
    }
}
