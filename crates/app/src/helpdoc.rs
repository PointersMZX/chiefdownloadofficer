//! The user guide inside the app: the Chinese pages of `docs/zh-hans/`, embedded at build time by
//! `build.rs`'s `helpdocs` (the English `docs/*.md` stay the website's), rendered as text in a
//! window of its own on a computer (About → User guide) and as a page of its own on a phone
//! (Help → the guide's pages). No images: a picture's place is a line with its description.

use egui::{Color32, FontFamily, FontId, Stroke, Ui};

use crate::dialogs::Outcome;
use crate::winui;

/// Every page of the Chinese user guide: its file in `docs/zh-hans/` and its Markdown.
pub static DOCS: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/helpdocs.rs"));

/// The Markdown of the page `name` (`video.md`), when there is such a page.
pub fn page(name: &str) -> Option<&'static str> {
    DOCS.iter().find(|(n, _)| *n == name).map(|(_, text)| *text)
}

/// What a click on a link asks for: another page of the guide (with a section), or a page outside
/// the guide, in the browser.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Page {
        page: String,
        anchor: Option<String>,
    },
    Url(String),
}

/// `"video.md#javascript-runtime"` (a doc string as the app's help links write it) as its page and
/// its section.
pub fn split_doc(doc: &str) -> (String, Option<String>) {
    match doc.split_once('#') {
        Some((file, anchor)) => (file.to_owned(), Some(anchor.to_owned())),
        None => (doc.to_owned(), None),
    }
}

/// Colours and type size of the guide's pages.
#[derive(Clone, Copy)]
pub struct Look {
    pub text: Color32,
    pub muted: Color32,
    pub link: Color32,
    pub code_bg: Color32,
    pub rule: Color32,
    pub size: f32,
}

impl Look {
    /// In a dialog on a computer: the interface's own colours and size.
    pub fn desktop() -> Self {
        Self {
            text: winui::TEXT(),
            muted: winui::MUTED(),
            link: winui::LINK(),
            code_bg: winui::FIELD(),
            rule: winui::FIELD_EDGE(),
            size: winui::tahoma().size,
        }
    }

    /// On a phone: its page tones, and a size a thumb reads.
    pub fn phone() -> Self {
        let t = crate::phonekit::tones();
        Self {
            text: t.on_surface,
            muted: t.on_surface_variant,
            link: t.primary,
            code_bg: t.container,
            rule: t.outline_variant,
            size: 16.0,
        }
    }
}

// ---- Markdown ---------------------------------------------------------------------------------

/// A run of text within a paragraph: its style, and the link it is part of.
#[derive(Clone, Default, Debug)]
struct Span {
    text: String,
    bold: bool,
    italic: bool,
    code: bool,
    link: Option<String>,
}

/// A block of a page.
#[derive(Debug)]
enum Block {
    Heading {
        level: u8,
        spans: Vec<Span>,
        id: String,
    },
    Para(Vec<Span>),
    Bullet {
        depth: u8,
        spans: Vec<Span>,
    },
    Number {
        depth: u8,
        label: String,
        spans: Vec<Span>,
    },
    Code(String),
    Table {
        head: Vec<Vec<Span>>,
        rows: Vec<Vec<Vec<Span>>>,
    },
    Quote(Vec<Span>),
    Rule,
    /// A picture's place: its description.
    Image(String),
}

/// A heading's id from its text (GitHub's rule: lower case, letters, digits, `_` and `-` kept,
/// spaces `-`).
fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_alphanumeric() || c == '_' || c == '-' {
            out.extend(c.to_lowercase());
        } else if c == ' ' {
            out.push('-');
        }
    }
    out
}

fn heading(t: &str) -> Option<(u8, &str)> {
    let n = t.chars().take_while(|c| *c == '#').count();
    if n == 0 || n > 6 {
        return None;
    }
    let rest = t[n..].trim();
    (!rest.is_empty()).then_some((n as u8, rest))
}

/// A heading's text and its id: its own `{#id}` at the end, else the slug of its text.
fn split_id(rest: &str) -> (String, String) {
    if let Some(open) = rest.rfind("{#")
        && rest.ends_with('}')
    {
        let id = rest[open + 2..rest.len() - 1].trim().to_string();
        let text = rest[..open].trim().to_string();
        if !id.is_empty() {
            return (text, id);
        }
    }
    let text = rest.to_string();
    let id = slug(&text);
    (text, id)
}

fn push_text(out: &mut Vec<Span>, st: &Span, text: &mut String) {
    if !text.is_empty() {
        out.push(Span {
            text: std::mem::take(text),
            bold: st.bold,
            italic: st.italic,
            code: st.code,
            link: st.link.clone(),
        });
    }
}

/// `s` starts with `[` (or `![` + 1): its label, its target, and how many bytes they take.
fn parse_link(s: &str) -> Option<(String, String, usize)> {
    let close = s.find(']')?;
    if s.as_bytes().get(close + 1) != Some(&b'(') {
        return None;
    }
    let rest = &s[close + 2..];
    let end = rest.find(')')?;
    Some((
        s[1..close].to_string(),
        rest[..end].trim().to_string(),
        close + 2 + end + 1,
    ))
}

/// The runs of a line of text: `**bold**`, `*italic*`, `` `code` ``, `[text](target)`,
/// `![alt](src)` (its alt text as a note).
fn inlines(s: &str) -> Vec<Span> {
    let mut out = Vec::new();
    inline_into(s, &Span::default(), &mut out);
    out
}

fn inline_into(s: &str, st: &Span, out: &mut Vec<Span>) {
    let bytes = s.as_bytes();
    let mut text = String::new();
    let mut i = 0usize;
    while i < s.len() {
        match bytes[i] {
            b'`' => {
                if let Some(rel) = s[i + 1..].find('`') {
                    push_text(out, st, &mut text);
                    out.push(Span {
                        text: s[i + 1..i + 1 + rel].to_string(),
                        code: true,
                        link: st.link.clone(),
                        ..Default::default()
                    });
                    i += rel + 2;
                    continue;
                }
            }
            b'!' if bytes.get(i + 1) == Some(&b'[') => {
                if let Some((alt, _, len)) = parse_link(&s[i + 1..]) {
                    push_text(out, st, &mut text);
                    out.push(Span {
                        text: alt,
                        italic: true,
                        ..Default::default()
                    });
                    i += 1 + len;
                    continue;
                }
            }
            b'[' => {
                if let Some((label, target, len)) = parse_link(&s[i..]) {
                    push_text(out, st, &mut text);
                    let mut inner = st.clone();
                    inner.link = Some(target);
                    inline_into(&label, &inner, out);
                    i += len;
                    continue;
                }
            }
            b'*' => {
                if bytes.get(i + 1) == Some(&b'*')
                    && s[i + 2..]
                        .chars()
                        .next()
                        .is_some_and(|c| !c.is_whitespace())
                    && let Some(rel) = s[i + 2..].find("**")
                {
                    let end = i + 2 + rel;
                    if s[..end].chars().last().is_some_and(|c| !c.is_whitespace()) {
                        push_text(out, st, &mut text);
                        let mut inner = st.clone();
                        inner.bold = true;
                        inline_into(&s[i + 2..end], &inner, out);
                        i = end + 2;
                        continue;
                    }
                }
                // italic: not inside a word (a path's `*.example.com` stays as it is)
                let open_ok = s[..i].chars().last().is_none_or(|c| !c.is_alphanumeric());
                if open_ok
                    && s[i + 1..]
                        .chars()
                        .next()
                        .is_some_and(|c| !c.is_whitespace())
                    && let Some(rel) = s[i + 1..].find('*')
                {
                    let end = i + 1 + rel;
                    if s[end + 1..]
                        .chars()
                        .next()
                        .is_none_or(|c| !c.is_alphanumeric())
                    {
                        push_text(out, st, &mut text);
                        let mut inner = st.clone();
                        inner.italic = true;
                        inline_into(&s[i + 1..end], &inner, out);
                        i = end + 1;
                        continue;
                    }
                }
            }
            _ => {}
        }
        let c = s[i..].chars().next().unwrap();
        text.push(c);
        i += c.len_utf8();
    }
    push_text(out, st, &mut text);
}

fn cjk(c: char) -> bool {
    ('\u{3000}'..='\u{9fff}').contains(&c) || ('\u{ff00}'..='\u{ffef}').contains(&c)
}

/// Lines of one paragraph joined: no space between two Chinese characters, a space between
/// Latin words.
fn joined(lines: &[String]) -> String {
    let mut out = String::new();
    for line in lines {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if !out.is_empty()
            && !(out.chars().last().is_some_and(cjk) || line.chars().next().is_some_and(cjk))
        {
            out.push(' ');
        }
        out.push_str(line);
    }
    out
}

fn table_row(line: &str) -> Vec<Vec<Span>> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    t.split('|').map(|c| inlines(c.trim())).collect()
}

fn is_sep(line: &str) -> bool {
    let t = line.trim();
    t.starts_with('|') && t.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

/// The picture a line is: `![alt](src)` and nothing else.
fn image_line(t: &str) -> Option<String> {
    if !t.starts_with("![") {
        return None;
    }
    let (alt, _, len) = parse_link(&t[1..])?;
    (len + 1 == t.len()).then_some(alt)
}

#[derive(PartialEq)]
enum Pending {
    None,
    Para,
    Bullet(u8),
    Number(u8, String),
    Quote,
}

/// A page's Markdown as its blocks.
fn blocks(md: &str) -> Vec<Block> {
    let text = md.replace("\r\n", "\n");
    let lines: Vec<&str> = text.lines().collect();
    let mut out: Vec<Block> = Vec::new();
    let mut pending: Vec<String> = Vec::new();
    let mut kind = Pending::None;
    let flush = |out: &mut Vec<Block>, kind: &mut Pending, pending: &mut Vec<String>| {
        let spans = inlines(&joined(pending));
        pending.clear();
        let k = std::mem::replace(kind, Pending::None);
        match k {
            Pending::None => {}
            Pending::Para => out.push(Block::Para(spans)),
            Pending::Bullet(d) => out.push(Block::Bullet { depth: d, spans }),
            Pending::Number(d, label) => out.push(Block::Number {
                depth: d,
                label,
                spans,
            }),
            Pending::Quote => out.push(Block::Quote(spans)),
        }
    };
    let mut i = 0usize;
    while i < lines.len() {
        let line = lines[i];
        let t = line.trim();
        if t.starts_with("```") || t.starts_with("~~~") {
            flush(&mut out, &mut kind, &mut pending);
            let fence = &t[..3];
            let mut code = String::new();
            i += 1;
            while i < lines.len() && !lines[i].trim().starts_with(fence) {
                code.push_str(lines[i]);
                code.push('\n');
                i += 1;
            }
            i += 1;
            out.push(Block::Code(code.trim_end_matches('\n').to_string()));
            continue;
        }
        if t.is_empty() {
            flush(&mut out, &mut kind, &mut pending);
            i += 1;
            continue;
        }
        if t.starts_with("<!--") {
            flush(&mut out, &mut kind, &mut pending);
            while i < lines.len() && !lines[i].contains("-->") {
                i += 1;
            }
            i += 1;
            continue;
        }
        if let Some((level, rest)) = heading(t) {
            flush(&mut out, &mut kind, &mut pending);
            let (title, id) = split_id(rest);
            out.push(Block::Heading {
                level,
                spans: inlines(&title),
                id,
            });
            i += 1;
            continue;
        }
        if matches!(t, "---" | "***" | "___") {
            flush(&mut out, &mut kind, &mut pending);
            out.push(Block::Rule);
            i += 1;
            continue;
        }
        if t.starts_with('|') && i + 1 < lines.len() && is_sep(lines[i + 1]) {
            flush(&mut out, &mut kind, &mut pending);
            let head = table_row(t);
            i += 2;
            let mut rows = Vec::new();
            while i < lines.len() && lines[i].trim().starts_with('|') {
                rows.push(table_row(lines[i]));
                i += 1;
            }
            out.push(Block::Table { head, rows });
            continue;
        }
        if let Some(rest) = t.strip_prefix('>') {
            flush(&mut out, &mut kind, &mut pending);
            kind = Pending::Quote;
            pending.push(rest.trim_start().to_string());
            i += 1;
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        let depth = (indent / 2).min(6) as u8;
        if let Some(rest) = t
            .strip_prefix("- ")
            .or_else(|| t.strip_prefix("* "))
            .or_else(|| t.strip_prefix("+ "))
        {
            flush(&mut out, &mut kind, &mut pending);
            kind = Pending::Bullet(depth);
            pending.push(rest.to_string());
            i += 1;
            continue;
        }
        let digits = t.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits > 0 && t[digits..].starts_with(". ") {
            flush(&mut out, &mut kind, &mut pending);
            kind = Pending::Number(depth, t[..digits + 1].to_string());
            pending.push(t[digits + 2..].to_string());
            i += 1;
            continue;
        }
        if let Some(alt) = image_line(t) {
            flush(&mut out, &mut kind, &mut pending);
            out.push(Block::Image(alt));
            i += 1;
            continue;
        }
        // A line of the block above it (a wrapped paragraph or list item), or a new paragraph.
        if kind == Pending::None {
            kind = Pending::Para;
        }
        pending.push(t.to_string());
        i += 1;
    }
    flush(&mut out, &mut kind, &mut pending);
    out
}

// ---- Rendering --------------------------------------------------------------------------------

/// A block's text as one laid-out job, and the links in it: (first character, end, target).
fn job(
    spans: &[Span],
    size: f32,
    look: &Look,
    bold_all: bool,
    width: f32,
) -> (egui::text::LayoutJob, Vec<(usize, usize, String)>) {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = width.max(40.0);
    let mut links = Vec::new();
    let mut chars = 0usize;
    for s in spans {
        let font = if s.code {
            FontId::monospace(size * 0.92)
        } else if s.bold || bold_all {
            FontId::new(size, FontFamily::Name("tahoma-bold".into()))
        } else {
            FontId::new(size, FontFamily::Name("tahoma".into()))
        };
        let format = egui::TextFormat {
            font_id: font,
            color: if s.link.is_some() {
                look.link
            } else {
                look.text
            },
            background: if s.code {
                look.code_bg
            } else {
                Color32::TRANSPARENT
            },
            italics: s.italic && !s.code,
            underline: if s.link.is_some() {
                Stroke::new(1.0, look.link)
            } else {
                Stroke::NONE
            },
            ..Default::default()
        };
        let n = s.text.chars().count();
        if let Some(target) = &s.link {
            links.push((chars, chars + n, target.clone()));
        }
        chars += n;
        job.append(&s.text, 0.0, format);
    }
    (job, links)
}

/// Where a link in the guide goes.
fn resolve(target: &str, page: &str) -> Action {
    if let Some(anchor) = target.strip_prefix('#') {
        return Action::Page {
            page: page.to_owned(),
            anchor: Some(anchor.to_owned()),
        };
    }
    if target.starts_with("http://")
        || target.starts_with("https://")
        || target.starts_with("mailto:")
    {
        return Action::Url(target.to_owned());
    }
    let (file, anchor) = match target.split_once('#') {
        Some((f, a)) => (f, Some(a.to_owned())),
        None => (target, None),
    };
    if file.ends_with(".md") {
        return Action::Page {
            page: file.to_owned(),
            anchor,
        };
    }
    // A file of the repository (docker/compose.yml, android/README.md…): on GitHub.
    let mut parts: Vec<&str> = vec!["docs", "zh-hans"];
    for part in file.split('/') {
        match part {
            ".." => {
                parts.pop();
            }
            "." | "" => {}
            p => parts.push(p),
        }
    }
    Action::Url(format!(
        "{}/blob/main/{}",
        crate::help::REPO,
        parts.join("/")
    ))
}

/// The link a click or the pointer is on: its target, when `clicked`; else the pointer is shown
/// as a hand over it.
fn link_at(
    ui: &Ui,
    resp: &egui::Response,
    rect: egui::Rect,
    g: &egui::Galley,
    links: &[(usize, usize, String)],
    page: &str,
) -> Option<Action> {
    if links.is_empty() {
        return None;
    }
    let clicked = resp.clicked();
    let pos = if clicked {
        resp.interact_pointer_pos()
    } else if resp.hovered() {
        resp.hover_pos()
    } else {
        return None;
    }?;
    let i = g.cursor_from_pos(pos - rect.min).index.0;
    let target = links
        .iter()
        .find(|(a, b, _)| i >= *a && i < *b)
        .map(|(_, _, t)| t.as_str())?;
    if clicked {
        return Some(resolve(target, page));
    }
    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    None
}

/// The page being laid out: its text size, look, width and name.
struct Ctx<'a> {
    size: f32,
    look: &'a Look,
    width: f32,
    page: &'a str,
}

/// One paragraph (or list item, or quote) in `ui`; the link clicked in it.
fn paragraph(
    ui: &mut Ui,
    spans: &[Span],
    c: &Ctx,
    lead: f32,
    marker: Option<&str>,
) -> Option<Action> {
    let (job, links) = job(spans, c.size, c.look, false, c.width - lead);
    let g = ui.painter().layout_job(job);
    let h = g.size().y;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(c.width, h), egui::Sense::click());
    if let Some(m) = marker {
        let font = FontId::new(c.size, FontFamily::Name("tahoma".into()));
        ui.painter()
            .text(rect.min, egui::Align2::LEFT_TOP, m, font, c.look.muted);
    }
    let at = rect.min + egui::vec2(lead, 0.0);
    ui.painter().galley(at, g.clone(), c.look.text);
    let inner = egui::Rect::from_min_size(at, g.size());
    link_at(ui, &resp, inner, &g, &links, c.page)
}

/// A heading's size from its level.
fn heading_size(level: u8, size: f32) -> f32 {
    match level {
        1 => size + 9.0,
        2 => size + 5.0,
        3 => size + 2.0,
        _ => size + 1.0,
    }
}

/// A table in `ui`: columns sized to their content, wrapped when wider than `width`.
fn table(
    ui: &mut Ui,
    head: &[Vec<Span>],
    rows: &[Vec<Vec<Span>>],
    size: f32,
    look: &Look,
    width: f32,
    page: &str,
) -> Option<Action> {
    let n = head.len();
    if n == 0 {
        return None;
    }
    let pad = 6.0;
    let mut cols = vec![0f32; n];
    for row in std::iter::once(head).chain(rows.iter().map(|r| r.as_slice())) {
        for (i, cell) in row.iter().enumerate() {
            let (job, _) = job(cell, size, look, false, f32::INFINITY);
            let g = ui.painter().layout_job(job);
            cols[i] = cols[i].max(g.size().x + 2.0 * pad);
        }
    }
    let total: f32 = cols.iter().sum();
    if total > width {
        let scale = width / total;
        for c in cols.iter_mut() {
            *c = (*c * scale).max(40.0);
        }
    }
    let mut action = None;
    for (r, row) in std::iter::once(head)
        .chain(rows.iter().map(|r| r.as_slice()))
        .enumerate()
    {
        let bold = r == 0;
        let mut cells = Vec::new();
        let mut h = 0f32;
        for (i, cell) in row.iter().enumerate() {
            let w = cols.get(i).copied().unwrap_or(60.0);
            let (job, links) = job(cell, size, look, bold, w - 2.0 * pad);
            let g = ui.painter().layout_job(job);
            h = h.max(g.size().y);
            cells.push((g, links));
        }
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(width, h + 2.0 * pad), egui::Sense::hover());
        let mut x = rect.min.x;
        for (i, (g, links)) in cells.iter().enumerate() {
            let w = cols.get(i).copied().unwrap_or(60.0);
            let at = egui::pos2(x + pad, rect.min.y + pad);
            ui.painter().galley(at, g.clone(), look.text);
            if let Some(a) = link_at(
                ui,
                &ui.interact(
                    egui::Rect::from_min_size(at, g.size()),
                    ui.scope_id().with(("guide-table", r, i)),
                    egui::Sense::click(),
                ),
                egui::Rect::from_min_size(at, g.size()),
                g,
                links,
                page,
            ) {
                action = Some(a);
            }
            x += w;
        }
        let y = rect.max.y;
        ui.painter().line_segment(
            [egui::pos2(rect.min.x, y), egui::pos2(rect.max.x, y)],
            Stroke::new(1.0, look.rule),
        );
    }
    ui.add_space(6.0);
    action
}

/// A page of the guide in `ui`, from its top; `anchor` scrolls to the heading with that id.
/// Returns the link clicked in it, if any.
pub fn render(ui: &mut Ui, name: &str, anchor: Option<&str>, look: &Look) -> Option<Action> {
    let Some(md) = page(name) else {
        let (job, _) = job(
            &[Span {
                text: name.to_owned(),
                ..Default::default()
            }],
            look.size,
            look,
            false,
            ui.available_width(),
        );
        let g = ui.painter().layout_job(job);
        let (rect, _) = ui.allocate_exact_size(g.size(), egui::Sense::hover());
        ui.painter().galley(rect.min, g, look.muted);
        return None;
    };
    let blocks = blocks(md);
    let size = look.size;
    let width = ui.available_width();
    let c = Ctx {
        size,
        look,
        width,
        page: name,
    };
    let mut action = None;
    let mut pending_anchor = anchor.map(str::to_owned);
    for block in &blocks {
        match block {
            Block::Heading { level, spans, id } => {
                ui.add_space(if *level == 1 { 4.0 } else { 14.0 });
                let s = heading_size(*level, size);
                let (job, _) = job(spans, s, look, true, width);
                let g = ui.painter().layout_job(job);
                let (rect, _) = ui.allocate_exact_size(g.size(), egui::Sense::hover());
                ui.painter().galley(rect.min, g, look.text);
                if pending_anchor.as_deref() == Some(id.as_str()) {
                    ui.scroll_to_rect(rect, Some(egui::Align::TOP));
                    pending_anchor = None;
                }
                ui.add_space(if *level == 1 { 6.0 } else { 4.0 });
            }
            Block::Para(spans) => {
                if let Some(a) = paragraph(ui, spans, &c, 0.0, None) {
                    action = Some(a);
                }
                ui.add_space(6.0);
            }
            Block::Bullet { depth, spans } => {
                let lead = 12.0 + f32::from(*depth) * 14.0;
                if let Some(a) = paragraph(ui, spans, &c, lead, Some("•")) {
                    action = Some(a);
                }
                ui.add_space(3.0);
            }
            Block::Number {
                depth,
                label,
                spans,
            } => {
                let lead = 12.0 + f32::from(*depth) * 14.0 + 8.0;
                if let Some(a) = paragraph(ui, spans, &c, lead, Some(label)) {
                    action = Some(a);
                }
                ui.add_space(3.0);
            }
            Block::Code(text) => {
                let font = FontId::monospace(size * 0.92);
                let job = egui::text::LayoutJob::simple(
                    text.clone(),
                    font,
                    look.text,
                    (width - 16.0).max(40.0),
                );
                let g = ui.painter().layout_job(job);
                let pad = 8.0;
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2(width, g.size().y + 2.0 * pad),
                    egui::Sense::hover(),
                );
                ui.painter().rect_filled(rect, 4.0, look.code_bg);
                ui.painter()
                    .galley(rect.min + egui::vec2(pad, pad), g, look.text);
                ui.add_space(6.0);
            }
            Block::Table { head, rows } => {
                if let Some(a) = table(ui, head, rows, size, look, width, name) {
                    action = Some(a);
                }
            }
            Block::Quote(spans) => {
                let (job, links) = job(spans, size, look, false, width - 16.0);
                let g = ui.painter().layout_job(job);
                let (rect, resp) = ui.allocate_exact_size(
                    egui::vec2(width, g.size().y.max(2.0)),
                    egui::Sense::click(),
                );
                ui.painter().rect_filled(
                    egui::Rect::from_min_size(
                        rect.min + egui::vec2(2.0, 0.0),
                        egui::vec2(3.0, rect.height()),
                    ),
                    0.0,
                    look.rule,
                );
                let at = rect.min + egui::vec2(12.0, 0.0);
                ui.painter().galley(at, g.clone(), look.muted);
                if let Some(a) = link_at(
                    ui,
                    &resp,
                    egui::Rect::from_min_size(at, g.size()),
                    &g,
                    &links,
                    name,
                ) {
                    action = Some(a);
                }
                ui.add_space(6.0);
            }
            Block::Rule => {
                ui.add_space(4.0);
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(width, 1.0), egui::Sense::hover());
                ui.painter().rect_filled(rect, 0.0, look.rule);
                ui.add_space(6.0);
            }
            Block::Image(alt) => {
                let spans = [Span {
                    text: format!("[图] {alt}"),
                    italic: true,
                    ..Default::default()
                }];
                let (job, _) = job(&spans, size * 0.92, look, false, width);
                let g = ui.painter().layout_job(job);
                let (rect, _) = ui.allocate_exact_size(g.size(), egui::Sense::hover());
                ui.painter().galley(rect.min, g, look.muted);
                ui.add_space(4.0);
            }
        }
    }
    action
}

/// The title of a page: its H1.
pub fn title_of(name: &str) -> String {
    let Some(md) = page(name) else {
        return name.to_owned();
    };
    for line in md.lines() {
        if let Some((1, rest)) = heading(line.trim()) {
            let (title, _) = split_id(rest);
            return title;
        }
    }
    name.to_owned()
}

// ---- The guide's window on a computer ----------------------------------------------------------

/// The guide's window on a computer: the page it shows, the section it scrolls to and the pages
/// before it (Back).
pub struct Guide {
    page: String,
    anchor: Option<String>,
    history: Vec<(String, Option<String>)>,
    /// The section to scroll to once the page is laid out.
    pending: Option<String>,
}

impl Default for Guide {
    fn default() -> Self {
        Self::new()
    }
}

impl Guide {
    pub fn new() -> Self {
        Self {
            page: "README.md".to_owned(),
            anchor: None,
            history: Vec::new(),
            pending: None,
        }
    }

    /// The guide's window; `Outcome::Open` while it stays.
    pub fn show(&mut self, ctx: &egui::Context) -> Outcome<()> {
        // The pages are Chinese in every interface language: their script's fonts load while
        // the window shows (as the language picker's do).
        crate::theme::all_scripts(ctx);
        let least = [480.0, 360.0];
        let start = [700.0, 540.0];
        let out = crate::dialogs::sizable_window(
            ctx,
            "guide",
            "User guide",
            least,
            start,
            false,
            winui::BG(),
            |ui, o, size| {
                let p = ui.painter().clone();
                let look = Look::desktop();
                let title = title_of(&self.page);
                // The top row: Back (when there is a page before this one), then the page's title.
                let base = o.y + 18.0;
                let mut x = o.x + 12.0;
                let back = !self.history.is_empty();
                let back_label = crate::i18n::tc("guide", "Back");
                let back_w = winui::text_width_font(&p, winui::tahoma(), back_label);
                if back && winui::link(ui, &p, x, base, back_label, "guide-back") {
                    if let Some((page, anchor)) = self.history.pop() {
                        self.page = page;
                        self.anchor = anchor.clone();
                        self.pending = anchor;
                    }
                    return Outcome::Open;
                }
                if back {
                    x += back_w + 16.0;
                }
                let (job, _) = job(
                    &[Span {
                        text: title.clone(),
                        bold: true,
                        ..Default::default()
                    }],
                    look.size + 2.0,
                    &look,
                    true,
                    (o.x + size[0] - 12.0 - x).max(40.0),
                );
                let g = ui.painter().layout_job(job);
                let (title_rect, _) = ui.allocate_exact_size(g.size(), egui::Sense::hover());
                // Put the title at the row (the allocation above is only for its size).
                let at = egui::pos2(x, o.y + 6.0);
                ui.painter().galley(at, g, look.text);
                let _ = title_rect;
                // The page's body, scrolled.
                let top = o.y + 30.0;
                let rect = egui::Rect::from_min_max(
                    egui::pos2(o.x + 12.0, top),
                    egui::pos2(o.x + size[0] - 12.0, o.y + size[1] - 8.0),
                );
                let mut area = ui.new_child(egui::UiBuilder::new().max_rect(rect));
                area.set_clip_rect(rect.intersect(ui.clip_rect()));
                let mut action = None;
                let anchor = self.pending.take();
                egui::ScrollArea::vertical()
                    .id_salt(("guide", self.page.as_str()))
                    .auto_shrink([false, false])
                    .show(&mut area, |ui| {
                        action = render(ui, &self.page, anchor.as_deref(), &look);
                    });
                if let Some(a) = action {
                    match a {
                        Action::Page { page, anchor } => {
                            self.history.push((self.page.clone(), self.anchor.clone()));
                            self.pending = anchor.clone();
                            self.page = page;
                            self.anchor = anchor;
                        }
                        Action::Url(url) => {
                            if !crate::offscreen() {
                                crate::launch::open(&url);
                            }
                        }
                    }
                }
                if winui::escape_pressed(ui) {
                    Outcome::Closed
                } else {
                    Outcome::Open
                }
            },
        );
        if !matches!(out, Outcome::Open) {
            crate::theme::interface_fonts(ctx);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_and_inline_runs() {
        let md = "# Title\n\n[← 返回](README.md) and **bold** `code` *it*\n\n## Section {#sec}\n\n- one\n  - two\n1. first\n\n```sh\nls\n```\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\n> quote\n\n![图](x.webp)\n\n---\n";
        let b = blocks(md);
        assert!(matches!(&b[0], Block::Heading { level: 1, id, .. } if id == "title"));
        assert!(
            matches!(&b[1], Block::Para(spans) if spans.iter().any(|s| s.link.as_deref() == Some("README.md")))
        );
        assert!(matches!(&b[2], Block::Heading { level: 2, id, .. } if id == "sec"));
        assert!(matches!(&b[3], Block::Bullet { depth: 0, .. }));
        assert!(matches!(&b[4], Block::Bullet { depth: 1, .. }));
        assert!(matches!(&b[5], Block::Number { label, .. } if label == "1."));
        assert!(matches!(&b[6], Block::Code(c) if c == "ls"));
        assert!(matches!(&b[7], Block::Table { head, rows } if head.len() == 2 && rows.len() == 1));
        assert!(matches!(&b[8], Block::Quote(_)));
        assert!(matches!(&b[9], Block::Image(alt) if alt == "图"));
        assert!(matches!(&b[10], Block::Rule));
    }

    #[test]
    fn links_resolve() {
        assert_eq!(
            resolve("video.md#javascript-runtime", "README.md"),
            Action::Page {
                page: "video.md".into(),
                anchor: Some("javascript-runtime".into())
            }
        );
        assert_eq!(
            resolve("#sec", "video.md"),
            Action::Page {
                page: "video.md".into(),
                anchor: Some("sec".into())
            }
        );
        assert_eq!(
            resolve("https://example.com/a", "video.md"),
            Action::Url("https://example.com/a".into())
        );
        // Built at run time: a literal starting with "../" is taken for a path the app reads
        // (tools/ci/tests/test_affected.py scans the sources for them).
        let up = ["..", "..", "docker", "compose.yml"].join("/");
        assert!(matches!(
            resolve(&up, "server.md"),
            Action::Url(u) if u.ends_with("/blob/main/docker/compose.yml")
        ));
    }

    #[test]
    fn every_english_doc_has_a_chinese_page() {
        // Two folders up from crates/app: the repository (not a `..` join, which the analyzer
        // would read as a path the app reads).
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .unwrap();
        let en = root.join("docs");
        let zh = en.join("zh-hans");
        for entry in std::fs::read_dir(&en).unwrap().flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|x| x != "md") {
                continue;
            }
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            assert!(zh.join(&name).is_file(), "docs/zh-hans/{name} is missing");
            assert!(page(&name).is_some(), "{name} isn't embedded");
        }
    }

    #[test]
    fn every_anchor_a_chinese_page_links_to_is_in_the_page_it_links_to() {
        for (name, md) in DOCS {
            for line in md.lines() {
                for span in inlines(line) {
                    let Some(target) = span.link else { continue };
                    if target.starts_with("http") || target.starts_with("mailto:") {
                        continue;
                    }
                    let (file, anchor) = match target.split_once('#') {
                        Some((f, a)) => (f, Some(a)),
                        None => (target.as_str(), None),
                    };
                    let Some(anchor) = anchor else { continue };
                    let file = if file.is_empty() { *name } else { file };
                    let Some(text) = page(file) else {
                        panic!("{name}: links to {target}, and there is no page {file}");
                    };
                    let ids: Vec<String> = blocks(text)
                        .iter()
                        .filter_map(|b| match b {
                            Block::Heading { id, .. } => Some(id.clone()),
                            _ => None,
                        })
                        .collect();
                    assert!(
                        ids.iter().any(|id| id == anchor),
                        "{name}: {target}: #{anchor} isn't a heading of {file}"
                    );
                }
            }
        }
    }
}
