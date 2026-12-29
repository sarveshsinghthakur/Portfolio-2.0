use crate::animations::transitions::init_reveals;
use crate::components::footer::SiteFooter;
use crate::components::poster::SeriesMark;
use crate::data::classic;
use crate::icons::Icon;
use leptos::prelude::*;

fn icon_for(index: usize) -> &'static str {
    match index % 3 {
        0 => "code-xml",
        1 => "brain-circuit",
        _ => "sparkles",
    }
}

#[component]
pub fn Blog() -> impl IntoView {
    let posts = classic().blog_posts.clone();

    Effect::new(move |_| {
        let cleanup = init_reveals();
        crate::animations::keep_until_cleanup(move || drop(cleanup));
    });

    view! {
        <div class="blog-page">
            <header class="blog-topbar">
                <a href="/" class="blog-brand" aria-label="Back to portfolio">
                    <SeriesMark/>
                </a>
                <nav class="blog-topnav" aria-label="Blog navigation">
                    <a href="/"><Icon name="house"/>"Portfolio"</a>
                    <a href="/#skills"><Icon name="cpu"/>"Skills"</a>
                    <a href="/#originals"><Icon name="film"/>"Projects"</a>
                    <a href="/#contact"><Icon name="mail"/>"Contact"</a>
                    <a href="/blog" class="active"><Icon name="newspaper"/>"Blog"</a>
                </nav>
            </header>

            <main class="blog-main">
                <section class="blog-hero">
                    <div class="blog-hero-copy">
                        <p class="blog-kicker reveal">"Blog"</p>
                        <h1 class="blog-heading reveal">
                            "Writing about full-stack development, data science, and AI."
                        </h1>
                        <p class="blog-intro">
                            "This blog page was added to your portfolio as requested. It keeps the same design language as the redesigned home page while introducing new writing focused on software engineering, data science, and how AI is transforming different fields."
                        </p>
                    </div>
                    <a class="btn btn-glass blog-back" href="/#top">
                        <Icon name="arrow-left"/>
                        "Back to Portfolio"
                    </a>
                </section>

                <section class="blog-grid">
                    {posts
                        .iter()
                        .enumerate()
                        .map(|(i, post)| {
                            view! {
                                <article class="blog-card reveal" style=format!("--i:{i}")>
                                    <div class="blog-icon"><Icon name=icon_for(i)/></div>
                                    <p class="blog-meta"><Icon name="clock"/>{post.read_time.clone()}</p>
                                    <h2 class="blog-card-title">{post.title.clone()}</h2>
                                    <p class="blog-excerpt">{post.excerpt.clone()}</p>
                                    <div class="blog-tags">
                                        {post
                                            .tags
                                            .iter()
                                            .map(|t| view! { <span class="blog-tag"><Icon name="tag"/>{t.clone()}</span> })
                                            .collect_view()}
                                    </div>
                                </article>
                            }
                        })
                        .collect_view()}
                </section>

                <section class="blog-articles">
                    {posts
                        .iter()
                        .enumerate()
                        .map(|(i, post)| {
                            view! {
                                <article class="blog-article reveal" style=format!("--i:{}", i.min(3))>
                                    <div class="blog-article-head">
                                        <div class="blog-icon"><Icon name=icon_for(i)/></div>
                                        <div>
                                            <p class="blog-meta"><Icon name="clock"/>{post.read_time.clone()}</p>
                                            <h2 class="blog-article-title">{post.title.clone()}</h2>
                                        </div>
                                    </div>
                                    <div class="blog-prose">
                                        {post
                                            .paragraphs
                                            .iter()
                                            .map(|p| view! { <p>{p.clone()}</p> })
                                            .collect_view()}
                                    </div>
                                </article>
                            }
                        })
                        .collect_view()}
                </section>

                <section class="blog-why">
                    <div class="blog-why-head">
                        <div>
                            <p class="blog-kicker">"Why This Matters"</p>
                            <h2 class="blog-why-title">
                                "A portfolio should show both execution and thinking."
                            </h2>
                        </div>
                        <a class="btn btn-crimson" href="/#contact" data-cursor="link">
                            <Icon name="send"/>
                            "Let's Connect"
                        </a>
                    </div>
                    <p class="blog-why-text">
                        "With this addition, your portfolio now shows not only projects and experience, but also your perspective on the future of software, data, and AI. That makes the site feel more complete, more intentional, and more aligned with the kind of technical identity you want to present."
                    </p>
                </section>

                <SiteFooter/>
            </main>
        </div>
    }
}
