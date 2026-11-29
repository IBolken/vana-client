//! Actor plates for Lua mods. The client owns their layout and picking in both interfaces.

use super::game_ui::{GameUi, HudFace};
use crate::render::mtext;
use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum Mode {
    #[default]
    Off,
    Friendly,
    Fightable,
    All,
}

impl Mode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Friendly => "friendly",
            Self::Fightable => "fightable",
            Self::All => "all",
        }
    }

    pub(super) fn includes(self, category: Category) -> bool {
        match self {
            Self::Off => false,
            Self::Friendly => category == Category::Friendly,
            Self::Fightable => category == Category::Fightable,
            Self::All => true,
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "off" => Self::Off,
            "friendly" => Self::Friendly,
            "fightable" => Self::Fightable,
            "all" => Self::All,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Category {
    Friendly,
    Fightable,
    Other,
}

impl Category {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Friendly => "friendly",
            Self::Fightable => "fightable",
            Self::Other => "other",
        }
    }
}

pub(super) fn category(w: &super::World, id: u32, e: &super::Entity) -> Category {
    use super::net::EntityKind;
    use super::target;
    if e.marks.trust {
        Category::Friendly
    } else if e.kind == EntityKind::Npc && e.mob && !e.marks.charm && !target::allied(w, id, e) {
        Category::Fightable
    } else if target::hostile(w, id, e) {
        Category::Other
    } else if e.kind == EntityKind::Player || target::talks_to(w, id) || target::allied(w, id, e) {
        Category::Friendly
    } else {
        Category::Other
    }
}

pub(super) fn claimed_by_others(w: &super::World, e: &super::Entity) -> bool {
    e.mob && e.claim != 0 && e.claim != w.my_id && !w.party.members().any(|m| m.id == e.claim)
}

pub(super) fn health(w: &super::World, id: u32, e: &super::Entity) -> Option<u8> {
    if e.no_gauge {
        return None;
    }
    if e.hpp_known {
        return Some(e.hpp.min(100));
    }
    w.party.members().find(|m| m.id == id).map(|m| m.hpp.min(100))
}

/// A plate's drawn bounds in UI units, with the depth of its actor anchor for picking.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Hit {
    pub id: u32,
    pub rect: [f32; 4],
    pub depth: f32,
    /// The name, bar and distance layout without Lua widgets.
    pub base: [f32; 4],
    pub anchor: [f32; 2],
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Style {
    pub width: f32,
    pub health_height: f32,
    pub text_scale: f32,
    pub name_scale: f32,
    pub distance_scale: f32,
    pub name_offset_y: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub gap: f32,
    pub range: f32,
    pub opacity: f32,
    pub stack: bool,
    pub show_name: bool,
    pub show_health: bool,
    pub show_percent: bool,
    pub show_distance: bool,
    pub name_colour: [u8; 4],
    pub friendly_colour: [u8; 4],
    pub fightable_colour: [u8; 4],
    pub other_colour: [u8; 4],
    pub claimed_colour: [u8; 4],
    pub background: [u8; 4],
    pub border: [u8; 4],
    pub selected_border: [u8; 4],
}

/// Fields a mod supplied. Leaving one out lets earlier mods or the client provide it.
#[derive(Default)]
pub(crate) struct StyleOverride {
    pub width: Option<f32>,
    pub health_height: Option<f32>,
    pub text_scale: Option<f32>,
    pub name_scale: Option<f32>,
    pub distance_scale: Option<f32>,
    pub name_offset_y: Option<f32>,
    pub offset_x: Option<f32>,
    pub offset_y: Option<f32>,
    pub gap: Option<f32>,
    pub range: Option<f32>,
    pub opacity: Option<f32>,
    pub stack: Option<bool>,
    pub show_name: Option<bool>,
    pub show_health: Option<bool>,
    pub show_percent: Option<bool>,
    pub show_distance: Option<bool>,
    pub name_colour: Option<[u8; 4]>,
    pub friendly_colour: Option<[u8; 4]>,
    pub fightable_colour: Option<[u8; 4]>,
    pub other_colour: Option<[u8; 4]>,
    pub claimed_colour: Option<[u8; 4]>,
    pub background: Option<[u8; 4]>,
    pub border: Option<[u8; 4]>,
    pub selected_border: Option<[u8; 4]>,
}

impl StyleOverride {
    fn apply(&self, s: &mut Style) {
        macro_rules! apply {
            ($($field:ident),+ $(,)?) => {$(
                s.$field = self.$field.unwrap_or(s.$field);
            )+};
        }
        apply!(
            width,
            health_height,
            text_scale,
            name_scale,
            distance_scale,
            name_offset_y,
            offset_x,
            offset_y,
            gap,
            range,
            opacity,
            stack,
            show_name,
            show_health,
            show_percent,
            show_distance,
            name_colour,
            friendly_colour,
            fightable_colour,
            other_colour,
            claimed_colour,
            background,
            border,
            selected_border,
        );
    }
}

#[derive(Default)]
pub(crate) struct Override {
    pub enabled: Option<bool>,
    pub text: Option<String>,
    pub health_colour: Option<[u8; 4]>,
    pub style: StyleOverride,
    pub widgets: Vec<Widget>,
}

pub(crate) struct Widget {
    /// Offset from the widget's point on the base plate and size, in shared UI units.
    pub rect: [f32; 4],
    /// Position on the base plate, from 0 (top/left) to 1 (bottom/right).
    pub anchor: [f32; 2],
    pub colour: [u8; 4],
    pub timer: Option<WidgetTimer>,
    pub content: Content,
}

impl Widget {
    fn bounds(&self, base: [f32; 4], scale: f32) -> [f32; 4] {
        let [x, y, w, h] = base;
        let [dx, dy, width, height] = self.rect.map(|value| value * scale);
        [x + w * self.anchor[0] + dx, y + h * self.anchor[1] + dy, width, height]
    }

    fn visible(&self, now: Instant) -> bool {
        self.timer.as_ref().is_none_or(|timer| timer.fraction(now).is_some())
            && !matches!(&self.content, Content::Text(text) if text.is_empty())
    }
}

pub(crate) enum Content {
    Text(String),
    Bar { value: f32, label: String, reverse: bool },
    Status(u16),
    Icon(super::lua::window::Icon),
    Rect,
}

pub(crate) struct WidgetTimer {
    pub started: Instant,
    pub duration: Duration,
    pub elapsed: Duration,
}

impl WidgetTimer {
    fn fraction(&self, now: Instant) -> Option<f32> {
        let elapsed = self.elapsed + now.saturating_duration_since(self.started);
        (elapsed < self.duration).then(|| elapsed.as_secs_f32() / self.duration.as_secs_f32())
    }
}

#[derive(Default)]
pub(crate) struct ModPlates {
    configs: Vec<(String, Option<Mode>, StyleOverride)>,
    actors: HashMap<u32, Vec<(String, Override)>>,
}

impl ModPlates {
    pub fn mode(&self) -> Mode {
        self.configs.iter().rev().find_map(|(_, want, _)| *want).unwrap_or_default()
    }

    pub fn config(&self) -> (Mode, Style) {
        let mut style = Style::default();
        for (_, _, want) in &self.configs {
            want.apply(&mut style);
        }
        (self.mode(), style)
    }

    pub fn set_config(&mut self, owner: String, config: Option<(Option<Mode>, StyleOverride)>) {
        self.configs.retain(|entry| entry.0 != owner);
        if let Some((mode, style)) = config {
            self.configs.push((owner, mode, style));
        }
    }

    pub(super) fn actor(&self, id: u32) -> ActorOverrides<'_> {
        ActorOverrides(self.actors.get(&id).map_or(&[], Vec::as_slice))
    }

    pub fn set_actor(&mut self, owner: String, id: u32, value: Option<Override>) {
        let entries = self.actors.entry(id).or_default();
        entries.retain(|entry| entry.0 != owner);
        if let Some(value) = value {
            entries.push((owner, value));
        } else if entries.is_empty() {
            self.actors.remove(&id);
        }
    }

    pub fn clear_actor(&mut self, id: u32) {
        self.actors.remove(&id);
    }

    pub fn clear_actors(&mut self) {
        self.actors.clear();
    }

    pub fn forget(&mut self, owner: &str) {
        self.configs.retain(|entry| entry.0 != owner);
        self.actors.retain(|_, entries| {
            entries.retain(|entry| entry.0 != owner);
            !entries.is_empty()
        });
    }
}

/// An actor's overrides in application order. Each mod keeps its own widgets.
#[derive(Clone, Copy)]
pub(super) struct ActorOverrides<'a>(&'a [(String, Override)]);

impl<'a> ActorOverrides<'a> {
    pub(super) fn latest<T>(self, field: impl Fn(&'a Override) -> Option<T>) -> Option<T> {
        self.0.iter().rev().find_map(|(_, value)| field(value))
    }

    pub(super) fn style(self, mut style: Style) -> Style {
        for (_, value) in self.0 {
            value.style.apply(&mut style);
        }
        style
    }

    pub(super) fn widgets(self) -> impl Iterator<Item = &'a Widget> {
        self.0.iter().flat_map(|(_, value)| &value.widgets)
    }
}

impl Default for Style {
    fn default() -> Self {
        Self {
            width: 122.0,
            health_height: 21.0,
            text_scale: 0.85,
            name_scale: 2.5,
            distance_scale: 0.8,
            name_offset_y: -1.0,
            offset_x: 0.0,
            offset_y: 0.0,
            gap: 3.0,
            range: 30.0,
            opacity: 1.0,
            stack: true,
            show_name: true,
            show_health: true,
            show_percent: false,
            show_distance: false,
            name_colour: [245, 244, 239, 255],
            friendly_colour: [95, 183, 118, 255],
            fightable_colour: [199, 78, 69, 255],
            other_colour: [103, 152, 195, 255],
            claimed_colour: [121, 121, 121, 255],
            background: [22, 22, 22, 232],
            border: [5, 5, 5, 240],
            selected_border: [225, 186, 100, 255],
        }
    }
}

/// The actor data this frame, borrowed from the world and the mods' retained styles.
pub(super) struct Plate<'a> {
    pub id: u32,
    pub name: std::borrow::Cow<'a, str>,
    pub anchor: [f32; 2],
    pub point: super::Vec3,
    pub depth: f32,
    pub distance: f32,
    pub selected: bool,
    /// Reserved space above the target cursor's anchor, in layout pixels.
    pub marker_clearance: Option<f32>,
    pub health: Option<u8>,
    pub colour: [u8; 4],
    pub style: Style,
    pub overrides: ActorOverrides<'a>,
}

impl Style {
    pub(super) fn health_colour(self, category: Category, claimed: bool) -> [u8; 4] {
        if claimed {
            self.claimed_colour
        } else {
            match category {
                Category::Friendly => self.friendly_colour,
                Category::Fightable => self.fightable_colour,
                Category::Other => self.other_colour,
            }
        }
    }
}

struct Layout {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    name_h: f32,
    bar_y: f32,
    bar_h: f32,
    name_em: f32,
    distance_em: f32,
    distance: Option<String>,
    em: f32,
    bounds: [f32; 4],
}

impl Layout {
    fn new(p: &Plate<'_>, scale: f32, measure: impl Fn(&str) -> f32, now: Instant) -> Option<Self> {
        if p.style.opacity <= 0.0 {
            return None;
        }
        let s = p.style;
        let em = scale * s.text_scale;
        let name_em = em * s.name_scale;
        let name_h = if s.show_name && !p.name.is_empty() { mtext::TEXT_EM * name_em } else { 0.0 };
        let bar_h = if s.show_health && p.health.is_some() { scale * s.health_height } else { 0.0 };
        let distance = s.show_distance.then(|| format!("{:.0} y", p.distance));
        let distance_em = em * s.distance_scale;
        let distance_h = if distance.is_some() { 20.0 * distance_em } else { 0.0 };
        // Positive Y moves the name down relative to the next row. Keep both rows inside the plate's bounds.
        let offset = if name_h > 0.0 && bar_h + distance_h > 0.0 { s.name_offset_y * scale } else { 0.0 };
        let bar_y = (name_h - offset).max(0.0);
        let h = name_h.max(bar_y + bar_h + distance_h);
        let name_width = if name_h > 0.0 { measure(&p.name) * name_em } else { 0.0 };
        let distance_width = distance.as_ref().map_or(0.0, |text| measure(text) * distance_em);
        let bar_width = if bar_h > 0.0 { s.width * scale } else { 0.0 };
        let width = name_width.max(distance_width).max(bar_width);
        let offset = if p.marker_clearance.is_some() { s.offset_y.min(0.0) } else { s.offset_y };
        let bottom = p.anchor[1] + (offset - 3.0) * scale - p.marker_clearance.unwrap_or(0.0);
        let x = p.anchor[0] + s.offset_x * scale - width * 0.5;
        let top = bottom - h;
        let (mut lo_x, mut lo_y, mut hi_x, mut hi_y) = (x, top, x + width, bottom);
        for widget in p.overrides.widgets().filter(|widget| widget.visible(now)) {
            let [wx, wy, ww, wh] = widget.bounds([x, top, width, h], scale);
            lo_x = lo_x.min(wx);
            lo_y = lo_y.min(wy);
            hi_x = hi_x.max(wx + ww);
            hi_y = hi_y.max(wy + wh);
        }
        let mut layout = Self {
            x,
            y: top,
            width,
            height: h,
            name_h,
            bar_y,
            bar_h,
            name_em,
            distance_em,
            distance,
            em,
            bounds: [lo_x, lo_y, hi_x - lo_x, hi_y - lo_y],
        };
        // A low attachment must clear the marker as well as the name and bar.
        if p.marker_clearance.is_some() {
            layout.shift((bottom - hi_y).min(0.0));
        }
        (layout.bounds[2] > 0.0 && layout.bounds[3] > 0.0).then_some(layout)
    }

    fn shift(&mut self, dy: f32) {
        self.y += dy;
        self.bounds[1] += dy;
    }

    fn base(&self) -> [f32; 4] {
        [self.x, self.y, self.width, self.height]
    }
}

pub(super) fn paint(
    gu: &mut GameUi,
    world: &super::World,
    plates: &mut [Plate<'_>],
    viewport: [f32; 2],
    scale: f32,
    shade: [f32; 3],
    occluded: impl Fn(super::Vec3) -> bool,
) -> Vec<Hit> {
    // The selected plate is placed first and never displaced by a neighbor. Order ties by id.
    plates.sort_unstable_by(|a, b| {
        b.selected.cmp(&a.selected).then(a.distance.total_cmp(&b.distance)).then(a.id.cmp(&b.id))
    });
    let mut hits = Vec::with_capacity(plates.len());
    let mut placed = Vec::new();
    let face = Some(HudFace::Bold);
    let now = Instant::now();
    for p in plates {
        let Some(mut layout) = Layout::new(p, scale, |text| gu.width_in(text, face), now) else { continue };
        // Cull offscreen plates before visibility rays and stacking.
        if !intersects_viewport(layout.bounds, viewport) || occluded(p.point) {
            continue;
        }
        if p.style.stack && !p.selected {
            let rect = stack(layout.bounds, &hits, p.style.gap * scale);
            layout.shift(rect[1] - layout.bounds[1]);
        }
        if !intersects_viewport(layout.bounds, viewport) {
            continue;
        }
        hits.push(Hit { id: p.id, rect: layout.bounds, depth: p.depth, base: layout.base(), anchor: p.anchor });
        placed.push((p, layout));
    }
    // When stacking is off, the selected or closest plate is both in front and the first pick.
    for (p, layout) in placed.into_iter().rev() {
        let base = layout.base();
        let Layout { x, y, width: w, name_h, bar_y, bar_h, name_em, distance_em, distance, em, .. } = layout;
        let s = p.style;
        let wash = |c: [u8; 4]| {
            let [r, g, b, a] = c.map(|n| f32::from(n) / 255.0);
            [
                (r * shade[0]).clamp(0.0, 1.0),
                (g * shade[1]).clamp(0.0, 1.0),
                (b * shade[2]).clamp(0.0, 1.0),
                a * s.opacity,
            ]
        };
        let text = |gu: &mut GameUi, value: &str, y: f32, em: f32| {
            let [r, g, b, a] = wash(s.name_colour).map(|v| (v * 128.0).round() as u8);
            let left = x + (w - gu.width_in(value, face) * em) * 0.5;
            gu.text_in(value, left + scale, y + scale, [0, 0, 0, a], em, face);
            gu.text_in(value, left, y, [b, g, r, a], em, face);
        };
        gu.depth(Some(p.depth));
        if name_h > 0.0 {
            text(gu, &p.name, y, name_em);
        }
        if let Some(hp) = p.health.filter(|_| bar_h > 0.0) {
            let bw = s.width * scale;
            let bx = x + (w - bw) * 0.5;
            let by = y + bar_y;
            let edge = scale.max(1.0).min(bar_h * 0.25);
            gu.rect(bx, by, bw, bar_h, wash(if p.selected { s.selected_border } else { s.border }));
            gu.rect(bx + edge, by + edge, bw - 2.0 * edge, bar_h - 2.0 * edge, wash(s.background));
            if hp > 0 {
                gu.rect(
                    bx + edge,
                    by + edge,
                    (bw - 2.0 * edge) * f32::from(hp) / 100.0,
                    bar_h - 2.0 * edge,
                    wash(p.colour),
                );
            }
            if s.show_percent {
                text(gu, &format!("{hp}%"), by, (bar_h / 16.0).min(em));
            }
        }
        if let Some(distance) = distance {
            text(gu, &distance, y + bar_y + bar_h, distance_em);
        }
        for widget in p.overrides.widgets().filter(|widget| widget.visible(now)) {
            let [x, y, w, h] = widget.bounds(base, scale);
            let tint = wash(widget.colour);
            match &widget.content {
                Content::Rect => gu.rect(x, y, w, h, tint),
                Content::Status(id) => {
                    if let Some(key) = gu.status_icon(false, *id) {
                        gu.image_rect(&key, x, y, w, h, tint);
                    }
                }
                Content::Icon(icon) => {
                    let size = w.min(h);
                    super::lua::window::icon(
                        gu,
                        Some(world),
                        *icon,
                        x + (w - size) * 0.5,
                        y + (h - size) * 0.5,
                        size,
                        tint.map(|v| (v * 255.0).round() as u8),
                    );
                }
                Content::Text(label) => {
                    let [r, g, b, a] = tint.map(|v| (v * 128.0).round() as u8);
                    let size = (h / 20.0).min(em).min(w / gu.width_in(label, face).max(1.0));
                    gu.text_in(label, x, y, [b, g, r, a], size, face);
                }
                Content::Bar { value, label, reverse } => {
                    let value = widget.timer.as_ref().map_or(*value, |timer| timer.fraction(now).unwrap_or(1.0));
                    let value = if *reverse { 1.0 - value } else { value };
                    gu.rect(x, y, w, h, wash(s.background));
                    if value > 0.0 {
                        gu.rect(x, y, w * value, h, tint);
                    }
                    if !label.is_empty() {
                        let [r, g, b, a] = wash(s.name_colour).map(|v| (v * 128.0).round() as u8);
                        let size = (h / 20.0).min(em).min(w / gu.width_in(label, face).max(1.0));
                        gu.text_in(
                            label,
                            x + (w - gu.width_in(label, face) * size).max(0.0) * 0.5,
                            y,
                            [b, g, r, a],
                            size,
                            face,
                        );
                    }
                }
            }
        }
    }
    gu.depth(None);
    hits
}

pub(super) fn intersects_viewport([x, y, w, h]: [f32; 4], [sw, sh]: [f32; 2]) -> bool {
    x < sw && y < sh && x + w > 0.0 && y + h > 0.0
}

pub(super) fn overlaps(a: [f32; 4], b: [f32; 4], gap: f32) -> bool {
    a[0] < b[0] + b[2] + gap && b[0] < a[0] + a[2] + gap && a[1] < b[1] + b[3] + gap && b[1] < a[1] + a[3] + gap
}

/// Move upward until the whole plate clears the plates already placed.
pub(super) fn stack(mut rect: [f32; 4], plates: &[Hit], gap: f32) -> [f32; 4] {
    while let Some(top) = plates.iter().filter(|p| overlaps(rect, p.rect, gap)).map(|p| p.rect[1]).reduce(f32::min) {
        let next = top - gap - rect[3];
        if next >= rect[1] {
            break;
        }
        rect[1] = next;
    }
    rect
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_uses_label_bounds_and_only_shows_known_health() {
        let now = Instant::now();
        let mods = ModPlates::default();
        let mut plate = Plate {
            id: 42,
            name: "Actor".into(),
            anchor: [100.0, 100.0],
            point: super::super::Vec3::ZERO,
            depth: 0.5,
            distance: 10.0,
            selected: false,
            marker_clearance: None,
            health: None,
            colour: [255; 4],
            style: Style::default(),
            overrides: mods.actor(42),
        };
        let label = Layout::new(&plate, 1.0, |_| 40.0, now).unwrap();
        assert!((label.bounds[2] - 85.0).abs() < 0.01);
        assert_eq!(label.bar_h, 0.0);
        plate.health = Some(0);
        let with_health = Layout::new(&plate, 1.0, |_| 40.0, now).unwrap();
        assert_eq!(with_health.bounds[2], plate.style.width);
        assert_eq!(with_health.bar_h, plate.style.health_height);
        assert!((with_health.bar_y - with_health.name_h - 1.0).abs() < 0.01);
        assert!((with_health.y + with_health.bar_y + with_health.bar_h - 97.0).abs() < 0.01);
        plate.style.name_offset_y = 3.0;
        let tighter = Layout::new(&plate, 1.0, |_| 40.0, now).unwrap();
        assert!((with_health.bar_y - tighter.bar_y - 4.0).abs() < 0.01);
        assert!((tighter.y + tighter.bar_y + tighter.bar_h - 97.0).abs() < 0.01);
        plate.style.show_distance = true;
        plate.style.distance_scale = 2.0;
        let with_distance = Layout::new(&plate, 1.0, |text| if text == "Actor" { 40.0 } else { 90.0 }, now).unwrap();
        assert_eq!(with_distance.name_em, tighter.name_em);
        assert!((with_distance.distance_em - 1.7).abs() < 0.01);
        assert!((with_distance.bounds[2] - 153.0).abs() < 0.01);
        plate.style.opacity = 0.0;
        assert!(Layout::new(&plate, 1.0, |_| 40.0, now).is_none());
    }

    #[test]
    fn timed_attachments_resume_and_clear_the_target_marker() {
        let now = Instant::now();
        let second = Duration::from_secs(1);
        let timer = WidgetTimer { started: now, duration: second * 3, elapsed: second };
        assert_eq!(timer.fraction(now), Some(1.0 / 3.0));
        assert_eq!(timer.fraction(now + second), Some(2.0 / 3.0));
        assert_eq!(timer.fraction(now + second * 2), None);

        let mut mods = ModPlates::default();
        mods.set_actor(
            "cast".into(),
            42,
            Some(Override {
                widgets: vec![Widget {
                    rect: [0.0, 40.0, 130.0, 12.0],
                    anchor: [0.0, 1.0],
                    colour: [255; 4],
                    timer: Some(timer),
                    content: Content::Bar { value: 1.0, label: "Cast".into(), reverse: false },
                }],
                ..Default::default()
            }),
        );
        let mut plate = Plate {
            id: 42,
            name: "Actor".into(),
            anchor: [100.0, 100.0],
            point: super::super::Vec3::ZERO,
            depth: 0.5,
            distance: 10.0,
            selected: true,
            marker_clearance: None,
            health: None,
            colour: [255; 4],
            style: Style { offset_y: 20.0, ..Default::default() },
            overrides: mods.actor(42),
        };
        for (clearance, scale) in [(12.0, 1.0), (48.0, 1.5)] {
            plate.marker_clearance = Some(clearance);
            let active = Layout::new(&plate, scale, |_| 40.0, now).unwrap();
            let expired = Layout::new(&plate, scale, |_| 40.0, now + second * 2).unwrap();
            let marker_top = plate.anchor[1] - clearance;
            assert!((marker_top - active.bounds[1] - active.bounds[3] - 3.0 * scale).abs() < 0.01);
            assert!(active.y < expired.y);
            assert!(active.bounds[2] > expired.bounds[2]);
        }
    }
}
