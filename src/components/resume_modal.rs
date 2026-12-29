use crate::animations::{key_of, listen_window, set_timeout};
use crate::app::AppState;
use crate::components::fx::{focus_id, use_media};
use crate::components::resume_section::ResumeSheet;
use crate::data::series;
use crate::icons::Icon;
use leptos::prelude::*;

/// Full-screen resume viewer. Desktop shows the PDF inline; phones get the
/// designed resume sheet plus an "open original PDF" link, because inline PDFs
/// are unreliable on mobile browsers.
#[component]
pub fn ResumeModal(state: AppState) -> impl IntoView {
    let small = use_media("(max-width: 767px)");
    let profile = series().profile.clone();
    let close = move || state.resume_open.set(false);

    Effect::new(move |_| {
        set_timeout(40, move || focus_id("resume-close"));
        let guard = listen_window("keydown", move |ev| {
            if key_of(&ev) == "Escape" {
                state.resume_open.set(false);
            }
        });
        crate::animations::keep_until_cleanup(move || drop(guard));
    });

    let pdf_src = format!("{}#view=FitH", profile.resume_pdf);

    view! {
        <div class="modal resume-modal" role="dialog" aria-modal="true" aria-label="Resume">
            <div class="resume-modal-head gutter">
                <p class="resume-modal-title">"The Full Story"</p>
                <div class="resume-modal-actions">
                    <a
                        class="btn btn-bone btn-small"
                        href=profile.resume_pdf.clone()
                        download="Sarvesh_Singh_Resume.pdf"
                    >
                        <Icon name="download"/>
                        "Download"
                    </a>
                    <button
                        id="resume-close"
                        type="button"
                        class="modal-close modal-close-inline"
                        aria-label="Close resume"
                        data-cursor="close"
                        on:click=move |_| close()
                    >
                        <Icon name="x"/>
                    </button>
                </div>
            </div>
            <div class="resume-modal-body gutter">
                {move || {
                    if small.get() {
                        view! {
                            <div class="resume-mobile-scroll">
                                <ResumeSheet/>
                                <a
                                    class="btn btn-glass btn-block resume-open-pdf"
                                    href=profile.resume_pdf.clone()
                                    target="_blank"
                                    rel="noreferrer"
                                >
                                    <Icon name="external-link"/>
                                    "Open original PDF"
                                </a>
                            </div>
                        }
                        .into_any()
                    } else {
                        view! {
                            <iframe
                                class="resume-iframe"
                                title="Sarvesh Singh resume (PDF)"
                                src=pdf_src.clone()
                            />
                        }
                        .into_any()
                    }
                }}
            </div>
        </div>
    }
}
