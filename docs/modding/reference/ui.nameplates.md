# ui.nameplates

The Modern client renders nameplates at the same actor anchors used by overhead names and target markers. Visible
plates replace the overhead names for the actors they cover. Players can select an actor by clicking its plate.
Vana owns placement, stacking, depth testing and hit testing. Lua can update appearance and content when game data
changes. Every function here requires the `ui.native` permission.

The player's setting is **Settings → Game → Interface → Nameplates**. It defaults to **Off**. An addon may supply
a temporary mode and style. The most recent explicit override wins for each field. Clearing an addon's
configuration restores earlier overrides or the client's defaults. Classic uses its existing labels.

## `ui.nameplates.configure`

```lua
ui.nameplates.configure({
    mode = "fightable", width = 120, health_height = 10,
    show_percent = true, claimed_colour = {121, 121, 121},
})
```

Passing `nil` clears this addon's configuration. A table replaces its previous configuration. Fields left out
can come from another addon, the player's mode, or the default style.

| Field | Default | Description |
| --- | --- | --- |
| `mode` | Player setting | `off`, `friendly`, `fightable` or `all`. Friendly includes other players, friendly NPCs and trusts. Fightable includes neutral attackable monsters. |
| `width`, `health_height` | 122, 21 | Bar dimensions in Modern UI units. |
| `text_scale`, `name_scale`, `distance_scale` | 0.85, 2.5, 0.8 | Overall text size and separate multipliers for the actor's name and distance. |
| `name_offset_y` | -1 | The name's vertical offset from the row below it, in Modern UI units. Positive values move the name toward the next row. |
| `opacity` | 1 | Overall opacity, from 0 to 1. |
| `offset_x`, `offset_y` | 0, 0 | Offset in UI units. Positive Y goes down. A selected plate still clears its marker. |
| `range` | 30 | Maximum distance from the player in yalms. |
| `stack`, `gap` | true, 3 | Stack overlapping plates with this gap between them. |
| `show_name`, `show_health` | true, true | Draw the name and an HP bar when HP is known. |
| `show_percent`, `show_distance` | false, false | Show HP percent or distance text. |
| `friendly_colour`, `fightable_colour`, `other_colour`, `claimed_colour` | Vana palette | Health fill by relation. A mob claimed outside your alliance uses the claimed color. |
| `name_colour`, `background`, `border`, `selected_border` | Vana palette | Text, bar background and borders. Colors are `{r, g, b, a?}` in 0–255. |

## `ui.nameplates.actor`

Replace your addon's per-actor override by server ID. Pass `nil` as the second argument to release it. An addon
may set `enabled` to override category eligibility while an effective mode is enabled. `false` restores the actor's
regular overhead name. Other optional fields are `text`, `health_colour`, `name_colour`, `border`, `selected_border`,
`width`, `opacity`, `show_name`, and `show_health`.
Each field uses the latest explicit value. Widgets from different addons are combined in order of application.
Overrides expire when the actor despawns or the player changes zones.

```lua
ui.nameplates.actor(actor_id, {
    widgets = {
        { type = "bar", x = 0, y = 32, w = 120, h = 12, duration = 2.5, text = "Cure",
          colour = {233, 175, 69} },
        { type = "status", x = 0, y = -20, w = 18, h = 18, id = status_id },
    },
})
```

Each addon may attach up to 32 widgets per actor. They draw relative to the top left of the base plate in Modern UI units. All accept `x`, `y`,
`w`, `h` and `colour`. `text` draws `text`, `rect` draws a solid rectangle, and `status` draws the
status icon for `id`. `bar` draws a fill at `value` (0–1) and optional `text`. A bar with a positive
`duration` fills over that many seconds and then disappears. Pass `elapsed` in seconds to resume an in-progress
cast when replacing the widget list. The renderer includes visible widgets in overlap and marker clearance.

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

## `ui.nameplates.visible`

```lua
for _, plate in ipairs(ui.nameplates.visible()) do
    log.info(tostring(plate.id))
end
```

Returns the plates placed in the last rendered frame, each with an actor server `id` and `x`, `y`, `w`, `h` in
window pixels. Bounds include attachments and can extend past the window edge. The selected plate comes first
when present, followed by nearer plates. The list is empty when no plates are displayed or game state is unavailable.

## `ui.nameplates.reset`

```lua
ui.nameplates.reset()
```

Releases this addon's configuration and actor overrides. Unloading it has the same effect.
