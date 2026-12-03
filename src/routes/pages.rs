use axum::extract::rejection::PathRejection;
use axum::extract::{Path, State};
use axum::http::{StatusCode, Uri};
use axum::response::{IntoResponse, Redirect, Response};
use maud::Markup;

use crate::locale::LocaleCtx;
use crate::state::AppState;
use crate::view::world::Island;
use crate::view::{self, Page, layout};

const RENAMED_PROJECTS: &[(&str, &str)] = &[
    ("helm-repository", "lib-helm-charts"),
    (
        "vogeez-authorization-service",
        "service-vogeez-authorization",
    ),
    ("teamspeak-bot", "service-teamspeak-bot"),
    ("portfolio", "service-portfolio"),
];

pub async fn home(State(state): State<AppState>, ctx: LocaleCtx) -> Markup {
    let m = ctx.messages.as_ref();
    let mut page = Page::with_full_title(
        &state,
        &ctx.locale,
        m,
        "",
        m.metadata.titles.home.clone(),
        m.metadata.description.clone(),
        view::home::body(&ctx.locale, m),
    );
    page.island = Some(Island::Overview);
    page.extra_schemas = view::home::extra_schemas(&state, &ctx.locale, m);
    layout(page)
}

pub async fn basecamp(State(state): State<AppState>, ctx: LocaleCtx) -> Markup {
    let m = ctx.messages.as_ref();
    let mut page = Page::new(
        &state,
        &ctx.locale,
        m,
        Island::Basecamp.path(),
        m.basecamp.page_title.clone(),
        m.basecamp.description.clone(),
        view::home::basecamp_body(&ctx.locale, m),
    );
    page.island = Some(Island::Basecamp);
    page.og_type = "profile";
    page.extra_schemas = view::home::basecamp_extra_schemas(&state, &ctx.locale, m);
    layout(page)
}

pub async fn experience(State(state): State<AppState>, ctx: LocaleCtx) -> Markup {
    let m = ctx.messages.as_ref();
    let mut page = Page::new(
        &state,
        &ctx.locale,
        m,
        Island::Experience.path(),
        m.metadata.titles.experience.clone(),
        m.experience.description.clone(),
        view::experience::body(&ctx.locale, m),
    );
    page.island = Some(Island::Experience);
    page.extra_schemas = view::experience::extra_schemas(&state, &ctx.locale, m);
    layout(page)
}

pub async fn about(State(state): State<AppState>, ctx: LocaleCtx) -> Markup {
    let m = ctx.messages.as_ref();
    let mut page = Page::new(
        &state,
        &ctx.locale,
        m,
        Island::About.path(),
        m.metadata.titles.about.clone(),
        m.about.description.clone(),
        view::about::body(&ctx.locale, m),
    );
    page.island = Some(Island::About);
    page.og_type = "profile";
    page.extra_schemas = view::about::extra_schemas(&state, &ctx.locale, m);
    layout(page)
}

pub async fn contact(State(state): State<AppState>, ctx: LocaleCtx) -> Markup {
    let m = ctx.messages.as_ref();
    let mut page = Page::new(
        &state,
        &ctx.locale,
        m,
        Island::Contact.path(),
        m.metadata.titles.contact.clone(),
        m.contact.description.clone(),
        view::contact::body(&ctx.locale, m),
    );
    page.island = Some(Island::Contact);
    page.extra_schemas = view::contact::extra_schemas(&state, &ctx.locale, m);
    layout(page)
}

pub async fn projects_list(State(state): State<AppState>, ctx: LocaleCtx) -> Markup {
    let m = ctx.messages.as_ref();
    let mut page = Page::new(
        &state,
        &ctx.locale,
        m,
        Island::Projects.path(),
        m.metadata.titles.projects.clone(),
        m.projects.description.clone(),
        view::projects::list_body(&ctx.locale, m),
    );
    page.island = Some(Island::Projects);
    page.extra_schemas = view::projects::list_extra_schemas(&state, &ctx.locale, m);
    layout(page)
}

fn not_found_page(state: &AppState, locale: &str, path: &str) -> Response {
    let messages = state.i18n.get(locale);
    let m = messages.as_ref();
    let body = view::not_found::body(locale, m);
    let page = Page::new(
        state,
        locale,
        m,
        path,
        m.notfound.title.clone(),
        m.notfound.message.clone(),
        body,
    );
    (StatusCode::NOT_FOUND, layout(page)).into_response()
}

pub async fn project_detail(
    State(state): State<AppState>,
    ctx: LocaleCtx,
    id: Result<Path<String>, PathRejection>,
) -> Response {
    let Ok(Path(id)) = id else {
        return not_found_page(&state, &ctx.locale, "/projects");
    };
    if let Some((_, renamed)) = RENAMED_PROJECTS.iter().find(|(old, _)| *old == id) {
        return Redirect::permanent(&format!("/{}/projects/{renamed}", ctx.locale)).into_response();
    }
    let m = ctx.messages.as_ref();
    let path = format!("/projects/{id}");
    let Some(project) = view::projects::find(m, &id) else {
        return not_found_page(&state, &ctx.locale, &path);
    };

    let mut page = Page::new(
        &state,
        &ctx.locale,
        m,
        &path,
        project.title.clone(),
        project.description.clone(),
        view::projects::detail_body(&ctx.locale, m, project),
    );
    page.island = Some(Island::Projects);
    page.og_type = "article";
    page.og_image = Some(if project.image.starts_with("http") {
        project.image.clone()
    } else {
        format!("{}{}", state.settings.base_url, project.image)
    });
    page.extra_schemas = view::projects::detail_extra_schemas(&state, &ctx.locale, m, project);
    layout(page).into_response()
}

pub async fn privacy(State(state): State<AppState>, ctx: LocaleCtx) -> Markup {
    let m = ctx.messages.as_ref();
    let mut page = Page::new(
        &state,
        &ctx.locale,
        m,
        "/privacy",
        m.privacy.title.clone(),
        m.privacy.description.clone(),
        view::legal::privacy_body(&ctx.locale, m),
    );
    page.extra_schemas = view::legal::privacy_extra_schemas(&state, &ctx.locale, m);
    layout(page)
}

pub async fn impressum(State(state): State<AppState>, ctx: LocaleCtx) -> Markup {
    let m = ctx.messages.as_ref();
    let mut page = Page::new(
        &state,
        &ctx.locale,
        m,
        "/impressum",
        m.impressum.title.clone(),
        m.impressum.description.clone(),
        view::legal::impressum_body(&ctx.locale, m),
    );
    page.extra_schemas = view::legal::impressum_extra_schemas(&state, &ctx.locale, m);
    layout(page)
}

pub async fn fallback_not_found(State(state): State<AppState>, uri: Uri) -> Response {
    let requested = uri.path().split('/').nth(1).unwrap_or_default();
    let locale = if state.i18n.has(requested) {
        requested.to_string()
    } else {
        state.settings.default_locale.clone()
    };
    not_found_page(&state, &locale, "/404")
}

#[cfg(test)]
mod tests {
    use super::RENAMED_PROJECTS;
    use crate::i18n::I18n;

    #[test]
    fn redirects_lead_to_live_projects_and_shadow_none() {
        let locales = ["en-US", "de-DE"].map(String::from);
        let i18n = I18n::load(&locales, "en-US").unwrap();
        for locale in &locales {
            let m = i18n.get(locale);
            let live = |id: &str| m.projects.items.iter().any(|p| p.id == id);
            for (old, new) in RENAMED_PROJECTS {
                assert!(live(new), "{new} in {locale}");
                assert!(!live(old), "{old} in {locale}");
            }
        }
    }
}
