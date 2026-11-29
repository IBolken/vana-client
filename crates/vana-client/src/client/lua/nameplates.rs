//! Lua changes retained by the native nameplate renderer (ui.nameplates).

use super::super::nameplates::{self, Content, Hit, Mode, Override, StyleOverride, Widget, WidgetTimer};
use super::api::{mod_id, need, world};
use super::vm::Vm;
use mlua::{Lua, Table};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

pub(super) fn listens(vm: &Vm) -> bool {
    vm.suspended.is_none()
        && (vm.has_handler("nameplate_added") || vm.has_handler("nameplate_removed"))
        && vm.st.borrow().granted.iter().any(|permission| permission == "ui.native")
}

pub(super) fn emit_visibility(vm: &Vm, ids: &[u32]) {
    if !listens(vm) {
        return;
    }
    let old = {
        let mut state = vm.st.borrow_mut();
        if state.nameplate_ids == ids {
            return;
        }
        std::mem::replace(&mut state.nameplate_ids, ids.to_vec())
    };
    for &id in old.iter().filter(|id| ids.binary_search(id).is_err()) {
        vm.emit("nameplate_removed", id);
    }
    for &id in ids.iter().filter(|id| old.binary_search(id).is_err()) {
        vm.emit("nameplate_added", id);
    }
}

fn info(lua: &Lua) -> Rc<RefCell<super::state::FrameInfo>> {
    lua.app_data_ref::<Rc<RefCell<super::state::FrameInfo>>>().map(|f| f.clone()).unwrap_or_default()
}

fn number(t: &Table, key: &str, low: f32, high: f32) -> mlua::Result<Option<f32>> {
    t.get::<Option<f32>>(key)?
        .map(|value| {
            if value.is_finite() {
                Ok(value.clamp(low, high))
            } else {
                Err(mlua::Error::runtime(format!("nameplates: {key} must be finite")))
            }
        })
        .transpose()
}

fn colour(t: &Table, key: &str) -> mlua::Result<Option<[u8; 4]>> {
    super::hud::colour(t.get(key)?)
}

fn text(t: &Table, key: &str) -> mlua::Result<Option<String>> {
    Ok(t.get::<Option<String>>(key)?.map(|s| s.chars().take(128).collect()))
}

fn mode(t: &Table) -> mlua::Result<Option<Mode>> {
    t.get::<Option<String>>("mode")?
        .map(|value| {
            Mode::parse(&value)
                .ok_or_else(|| mlua::Error::runtime("nameplates: mode is off, friendly, fightable or all"))
        })
        .transpose()
}

fn style(t: &Table) -> mlua::Result<StyleOverride> {
    let mut s = StyleOverride::default();
    for (key, field, lo, hi) in [
        ("width", &mut s.width, 24.0, 400.0),
        ("health_height", &mut s.health_height, 2.0, 48.0),
        ("text_scale", &mut s.text_scale, 0.35, 2.0),
        ("name_scale", &mut s.name_scale, 0.5, 3.0),
        ("distance_scale", &mut s.distance_scale, 0.35, 2.0),
        ("name_offset_y", &mut s.name_offset_y, -24.0, 8.0),
        ("offset_x", &mut s.offset_x, -100.0, 100.0),
        ("offset_y", &mut s.offset_y, -100.0, 100.0),
        ("gap", &mut s.gap, 0.0, 30.0),
        ("range", &mut s.range, 1.0, 100.0),
        ("opacity", &mut s.opacity, 0.0, 1.0),
    ] {
        *field = number(t, key, lo, hi)?;
    }
    for (key, field) in [
        ("stack", &mut s.stack),
        ("show_name", &mut s.show_name),
        ("show_health", &mut s.show_health),
        ("show_percent", &mut s.show_percent),
        ("show_distance", &mut s.show_distance),
    ] {
        *field = t.get(key)?;
    }
    for (key, field) in [
        ("name_colour", &mut s.name_colour),
        ("friendly_colour", &mut s.friendly_colour),
        ("fightable_colour", &mut s.fightable_colour),
        ("other_colour", &mut s.other_colour),
        ("claimed_colour", &mut s.claimed_colour),
        ("background", &mut s.background),
        ("border", &mut s.border),
        ("selected_border", &mut s.selected_border),
    ] {
        *field = colour(t, key)?;
    }
    Ok(s)
}

fn widget(t: Table) -> mlua::Result<Widget> {
    let anchor = match t.get::<Option<String>>("anchor")?.as_deref() {
        None | Some("top_left") => [0.0, 0.0],
        Some("top") => [0.5, 0.0],
        Some("top_right") => [1.0, 0.0],
        Some("left") => [0.0, 0.5],
        Some("center") => [0.5, 0.5],
        Some("right") => [1.0, 0.5],
        Some("bottom_left") => [0.0, 1.0],
        Some("bottom") => [0.5, 1.0],
        Some("bottom_right") => [1.0, 1.0],
        _ => return Err(mlua::Error::runtime("nameplates: invalid widget anchor")),
    };
    let duration = number(&t, "duration", 0.0, 3600.0)?;
    let elapsed = number(&t, "elapsed", 0.0, 3600.0)?.unwrap_or_default();
    let timer = duration.filter(|&seconds| seconds > 0.0).map(|seconds| WidgetTimer {
        started: Instant::now(),
        duration: Duration::from_secs_f32(seconds),
        elapsed: Duration::from_secs_f32(elapsed.min(seconds)),
    });
    let content = match t.get::<String>("type")?.as_str() {
        "text" => Content::Text(text(&t, "text")?.unwrap_or_default()),
        "rect" => Content::Rect,
        "status" => Content::Status(t.get("id")?),
        "icon" => Content::Icon(super::window::Icon::of(t.get::<Option<String>>("kind")?.as_deref(), t.get("id")?)),
        "bar" => Content::Bar {
            value: number(&t, "value", 0.0, 1.0)?.unwrap_or(1.0),
            label: text(&t, "text")?.unwrap_or_default(),
            reverse: t.get::<Option<bool>>("reverse")?.unwrap_or(false),
        },
        _ => return Err(mlua::Error::runtime("nameplates: widget type is text, rect, status, icon or bar")),
    };
    Ok(Widget {
        rect: [
            number(&t, "x", -400.0, 400.0)?.unwrap_or(0.0),
            number(&t, "y", -400.0, 400.0)?.unwrap_or(0.0),
            number(&t, "w", 1.0, 400.0)?.unwrap_or(18.0),
            number(&t, "h", 1.0, 160.0)?.unwrap_or(18.0),
        ],
        anchor,
        colour: colour(&t, "colour")?.unwrap_or([255; 4]),
        timer,
        content,
    })
}

fn actor(t: &Table) -> mlua::Result<Override> {
    let widgets = if let Some(list) = t.get::<Option<Table>>("widgets")? {
        if list.raw_len() > 32 {
            return Err(mlua::Error::runtime("nameplates: at most 32 widgets per actor and mod"));
        }
        (1..=list.raw_len()).map(|index| list.raw_get(index).and_then(widget)).collect::<mlua::Result<_>>()?
    } else {
        Vec::new()
    };
    Ok(Override {
        enabled: t.get("enabled")?,
        text: text(t, "text")?,
        health_colour: colour(t, "health_colour")?,
        style: style(t)?,
        widgets,
    })
}

fn plate_value(lua: &Lua, w: &super::World, hit: &Hit, window: [f32; 2]) -> mlua::Result<Option<Table>> {
    let Some(actor) = w.entities.get(&hit.id) else { return Ok(None) };
    let [sx, sy] = [window[0] / w.ui_wh.0.max(1.0), window[1] / w.ui_wh.1.max(1.0)];
    let [x, y, width, height] = hit.rect;
    let [bx, by, bw, bh] = hit.base;
    let plate = lua.create_table()?;
    plate.set("id", hit.id)?;
    plate.set("x", x * sx)?;
    plate.set("y", y * sy)?;
    plate.set("w", width * sx)?;
    plate.set("h", height * sy)?;
    plate.set("base_x", bx * sx)?;
    plate.set("base_y", by * sy)?;
    plate.set("base_w", bw * sx)?;
    plate.set("base_h", bh * sy)?;
    plate.set("anchor_x", hit.anchor[0] * sx)?;
    plate.set("anchor_y", hit.anchor[1] * sy)?;
    plate.set("category", nameplates::category(w, hit.id, actor).name())?;
    plate.set("selected", w.target == Some(hit.id))?;
    plate.set("claimed_by_others", nameplates::claimed_by_others(w, actor))?;
    plate.set("hpp", nameplates::health(w, hit.id, actor))?;
    plate.set("distance", actor.pos.distance(w.pos))?;
    Ok(Some(plate))
}

pub(super) fn install(lua: &Lua, ui: &Table) -> mlua::Result<()> {
    let plates = lua.create_table()?;
    plates.set(
        "configure",
        lua.create_function(|lua, spec: Option<Table>| {
            need(lua, "ui.native")?;
            let value = spec.as_ref().map(|t| Ok::<_, mlua::Error>((mode(t)?, style(t)?))).transpose()?;
            info(lua).borrow_mut().nameplates.set_config(mod_id(lua)?, value);
            Ok(())
        })?,
    )?;
    plates.set(
        "mode",
        lua.create_function(|lua, ()| {
            need(lua, "ui.native")?;
            Ok(info(lua).borrow().nameplates.mode().name())
        })?,
    )?;
    plates.set(
        "actor",
        lua.create_function(|lua, (id, spec): (u32, Option<Table>)| {
            need(lua, "ui.native")?;
            let value = spec.as_ref().map(actor).transpose()?;
            info(lua).borrow_mut().nameplates.set_actor(mod_id(lua)?, id, value);
            Ok(())
        })?,
    )?;
    plates.set(
        "get",
        lua.create_function(|lua, id: u32| {
            need(lua, "ui.native")?;
            let Some(w) = world(lua).ok().filter(|w| w.nameplates_displayed()) else { return Ok(None) };
            let Some(hit) = w.nameplate_hits.iter().find(|hit| hit.id == id) else { return Ok(None) };
            plate_value(lua, w, hit, info(lua).borrow().window)
        })?,
    )?;
    plates.set(
        "hovered",
        lua.create_function(|lua, ()| {
            need(lua, "ui.native")?;
            let Some((w, cursor)) = world(lua).ok().zip(super::input::world_cursor(lua)) else { return Ok(None) };
            if super::super::text_field_open(w) || super::super::window_over_actions(w) {
                return Ok(None);
            }
            let size = info(lua).borrow().window;
            Ok(super::super::App::nameplate_under_pointer(w, cursor, size))
        })?,
    )?;
    plates.set(
        "visible",
        lua.create_function(|lua, ()| {
            need(lua, "ui.native")?;
            let out = lua.create_table()?;
            let Some(w) = world(lua).ok().filter(|w| w.nameplates_displayed()) else { return Ok(out) };
            let window = info(lua).borrow().window;
            let mut index = 1;
            for hit in &w.nameplate_hits {
                if let Some(value) = plate_value(lua, w, hit, window)? {
                    out.raw_set(index, value)?;
                    index += 1;
                }
            }
            Ok(out)
        })?,
    )?;
    plates.set(
        "reset",
        lua.create_function(|lua, ()| {
            need(lua, "ui.native")?;
            info(lua).borrow_mut().nameplates.forget(&mod_id(lua)?);
            Ok(())
        })?,
    )?;
    ui.set("nameplates", plates)
}
