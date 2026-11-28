//! Lua changes retained by the native Modern nameplate renderer (ui.nameplates).

use super::super::nameplates::{BarTimer, Content, Mode, Override, StyleOverride, Widget};
use super::api::{mod_id, need, world};
use mlua::{Lua, Table};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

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

fn style(t: &Table) -> mlua::Result<(Option<Mode>, StyleOverride)> {
    let mut s = StyleOverride::default();
    let mode = t
        .get::<Option<String>>("mode")?
        .map(|value| {
            Mode::parse(&value)
                .ok_or_else(|| mlua::Error::runtime("nameplates: mode is off, friendly, fightable or all"))
        })
        .transpose()?;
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
    Ok((mode, s))
}

fn widget(t: Table) -> mlua::Result<Widget> {
    let content = match t.get::<String>("type")?.as_str() {
        "text" => Content::Text(text(&t, "text")?.unwrap_or_default()),
        "rect" => Content::Rect,
        "status" => Content::Status(t.get("id")?),
        "bar" => {
            let total = number(&t, "duration", 0.0, 3600.0)?;
            let elapsed = number(&t, "elapsed", 0.0, 3600.0)?.unwrap_or_default();
            let timer = total.filter(|&s| s > 0.0).map(|s| BarTimer {
                started: Instant::now(),
                duration: Duration::from_secs_f32(s),
                elapsed: Duration::from_secs_f32(elapsed.min(s)),
            });
            Content::Bar {
                value: number(&t, "value", 0.0, 1.0)?.unwrap_or(1.0),
                label: text(&t, "text")?.unwrap_or_default(),
                timer,
            }
        }
        _ => return Err(mlua::Error::runtime("nameplates: widget type is text, rect, status or bar")),
    };
    Ok(Widget {
        rect: [
            number(&t, "x", -400.0, 400.0)?.unwrap_or(0.0),
            number(&t, "y", -400.0, 400.0)?.unwrap_or(0.0),
            number(&t, "w", 1.0, 400.0)?.unwrap_or(18.0),
            number(&t, "h", 1.0, 160.0)?.unwrap_or(18.0),
        ],
        colour: colour(&t, "colour")?.unwrap_or([255; 4]),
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
        name_colour: colour(t, "name_colour")?,
        border: colour(t, "border")?,
        selected_border: colour(t, "selected_border")?,
        opacity: number(t, "opacity", 0.0, 1.0)?,
        width: number(t, "width", 24.0, 400.0)?,
        show_name: t.get("show_name")?,
        show_health: t.get("show_health")?,
        widgets,
    })
}

pub(super) fn install(lua: &Lua, ui: &Table) -> mlua::Result<()> {
    let plates = lua.create_table()?;
    plates.set(
        "configure",
        lua.create_function(|lua, spec: Option<Table>| {
            need(lua, "ui.native")?;
            let value = spec.as_ref().map(style).transpose()?;
            info(lua).borrow_mut().nameplates.set_config(mod_id(lua)?, value);
            Ok(())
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
            let [ww, wh] = info(lua).borrow().window;
            let scale = [ww / w.ui_wh.0.max(1.0), wh / w.ui_wh.1.max(1.0)];
            for (i, hit) in w.nameplate_hits.iter().filter(|hit| w.entities.contains_key(&hit.id)).enumerate() {
                let [x, y, width, height] = hit.rect;
                let plate = lua.create_table()?;
                plate.set("id", hit.id)?;
                plate.set("x", x * scale[0])?;
                plate.set("y", y * scale[1])?;
                plate.set("w", width * scale[0])?;
                plate.set("h", height * scale[1])?;
                out.raw_set(i + 1, plate)?;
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
