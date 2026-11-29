# ui.nameplates

In both Classic and Modern, Vana renders nameplates at the actor anchors used by overhead names and target markers. Visible
plates replace the overhead names for the actors they cover. Players can select an actor by clicking its plate.
Both interfaces use the same scale and reserve enough space at the target anchor to clear either interface's cursor.
Vana owns placement, stacking, depth testing and hit testing. Lua can update appearance and content when game data
changes. Every function here requires the `ui.native` permission.

An addon enables nameplates by setting a mode through this API. Each field uses the most recent explicit override.
Clearing an addon's configuration restores earlier overrides or the defaults. The default mode is `off`.

## `ui.nameplates.configure`

```lua
ui.nameplates.configure({
    mode = "fightable", width = 120, health_height = 10,
    show_percent = true, claimed_colour = {121, 121, 121},
})
```

Passing `nil` clears this addon's configuration. A table replaces its previous configuration.
Omitted fields inherit another addon's override or the default.

| Field | Default | Description |
| --- | --- | --- |
| `mode` | `off` | `off`, `friendly`, `fightable` or `all`. Friendly includes other players, friendly NPCs and trusts. Fightable includes neutral attackable monsters. |
| `width`, `health_height` | 122, 21 | Bar dimensions in shared UI units. |
| `text_scale`, `name_scale`, `distance_scale` | 0.85, 2.5, 0.8 | Overall text size and separate multipliers for the actor's name and distance. |
| `name_offset_y` | -1 | The name's vertical offset from the row below it, in UI units. Positive values move the name toward the next row. |
| `opacity` | 1 | Overall opacity, from 0 to 1. |
| `offset_x`, `offset_y` | 0, 0 | Offset in UI units. Positive Y goes down. A selected plate still clears its marker. |
| `range` | 30 | Maximum distance from the player in yalms. |
| `stack`, `gap` | true, 3 | Stack overlapping plates with this gap between them. |
| `show_name`, `show_health` | true, true | Draw the name and an HP bar when HP is known. |
| `show_percent`, `show_distance` | false, false | Show HP percent or distance text. |
| `friendly_colour`, `fightable_colour`, `other_colour`, `claimed_colour` | Vana palette | Health fill by relation. A mob claimed outside your alliance uses the claimed color. |
| `name_colour`, `background`, `border`, `selected_border` | Vana palette | Text, bar background and borders. Colors are `{r, g, b, a?}` in 0–255. |

## `ui.nameplates.mode`

Returns the effective mode across all addons. The result is `off`, `friendly`, `fightable`, or `all`.

## `ui.nameplates.actor`

Replace your addon's per-actor override by server ID. Pass `nil` as the second argument to release it. An addon
may set `enabled` to override category eligibility while an effective mode is enabled. `false` restores the actor's
regular overhead name. An override accepts all layout and style fields from `configure` plus `text` and
`health_colour`. Set the mode through `configure`. Actor fields take precedence over the global style.
Each field uses the latest explicit actor value. Widgets from different addons are combined in order of application.
Overrides expire when the actor despawns or the player changes zones.

```lua
ui.nameplates.actor(actor_id, {
    widgets = {
        { type = "bar", anchor = "bottom", x = -60, y = 2, w = 120, h = 12, duration = 2.5, text = "Cure",
          colour = {233, 175, 69} },
        { type = "status", x = 0, y = -20, w = 18, h = 18, id = status_id, duration = known_duration },
    },
})
```

Each addon may attach up to 32 widgets per actor. All accept `x`, `y`, `w`, `h`, and `colour`. The offsets
place the widget's top left relative to its `anchor` on the base plate. The anchors are `top_left` (default), `top`,
`top_right`, `left`, `center`, `right`, `bottom_left`, `bottom`, and `bottom_right`.

- `text` draws `text`. `rect` draws a solid rectangle. `status` draws the status icon for `id`.
- `icon` centers a game icon in the rectangle. Its `kind` is `item` (default), `status`, `spell`, or `ability`.
  Pass the icon's game `id`.
- `bar` draws a fill at `value` (0–1) and optional `text`. A timed bar uses the elapsed fraction as its fill.
  Set `reverse = true` to invert the fill and make a timed bar drain.

Give any widget a positive `duration` in seconds to hide it on expiry. `elapsed` resumes a timer when replacing
the widget list. When the effect duration is unknown, omit `duration` and remove the widget when the effect ends.
Visible widgets take part in stacking and target-marker clearance.

Use actor data from `game.entity(id)` and observations from the documented game events to decide what to attach.
The renderer handles movement and timed fills between updates. Available HP, cast information, and status effects
depend on what the client has received or observed.

## `ui.nameplates.hovered`

```lua
local actor_id = ui.nameplates.hovered()
```

Returns the actor's server ID under the pointer. It uses the same hit test as click-to-target and leaves the current
target alone. Returns `nil` when the pointer is outside the world, a window or HUD panel blocks it, or no clickable
plate is under it. This lookup can run in a keybind callback without a mouse click.

## `ui.nameplates.get`

`ui.nameplates.get(id)` returns the same entry as [`visible`](#uinameplatesvisible) for one actor server ID.
It returns `nil` when the actor's plate is unavailable.

## `ui.nameplates.visible`

```lua
for _, plate in ipairs(ui.nameplates.visible()) do
    log.info(tostring(plate.id))
end
```

Returns the plates placed in the last rendered frame. The selected plate comes first when present, followed by
nearer plates. The list is empty when no plates are displayed or game state is unavailable.

| Fields | Meaning |
| --- | --- |
| `id` | Actor server ID. |
| `x`, `y`, `w`, `h` | Drawn bounds including widgets, in window pixels. Bounds can extend past the window edge. |
| `base_x`, `base_y`, `base_w`, `base_h` | Bounds of the base plate, excluding widgets, in window pixels. |
| `anchor_x`, `anchor_y` | Projected actor or target marker anchor in window pixels. |
| `category`, `selected`, `claimed_by_others` | Current actor relation (`friendly`, `fightable`, or `other`), selection, and claim. |
| `hpp`, `distance` | Current HP percent when known and distance in yalms. |

## Visibility events

Use [`nameplate_added`](events.md#nameplate_added) and [`nameplate_removed`](events.md#nameplate_removed)
to attach and clear widgets as plates enter and leave view.

## `ui.nameplates.reset`

```lua
ui.nameplates.reset()
```

Releases this addon's configuration and actor overrides. Unloading it has the same effect.
