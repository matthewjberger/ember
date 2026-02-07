<h1 align="center">ember 🔥</h1>

<p align="center">
  <a href="https://github.com/matthewjberger/ember"><img alt="github" src="https://img.shields.io/badge/github-matthewjberger/ember-8da0cb?style=for-the-badge&labelColor=555555&logo=github" height="20"></a>
  <a href="https://github.com/matthewjberger/ember/blob/main/LICENSE-MIT"><img alt="license" src="https://img.shields.io/badge/license-MIT%2FApache--2.0-blue?style=for-the-badge&labelColor=555555" height="20"></a>
</p>

<p align="center"><strong>A terminal game engine for Rust, powered by an ECS architecture.</strong></p>

Ember turns your terminal into a game console. It provides an entity-component-system world, a double-buffered character renderer, collision detection, pathfinding, particles, tweens, UI widgets, and a state machine &mdash; everything you need to build games that run in any terminal.

## Features

| Feature | Description |
|---------|-------------|
| **ECS World** | Entity-component-system via `freecs` with 12 built-in components and bitmask queries |
| **Double-Buffered Rendering** | Flicker-free terminal output &mdash; only changed cells are written each frame |
| **Collision Detection** | Spatial-grid broadphase with AABB narrowphase, layer/mask filtering, and resolution helpers |
| **A* Pathfinding** | Grid-based pathfinding with optional diagonal movement |
| **Particle System** | Configurable emitters with direction, spread, speed, lifetime, and per-particle colors |
| **Tweens & Easing** | Smooth value interpolation with Linear, EaseIn, EaseOut, and EaseInOut curves |
| **Sprite Animation** | Frame-based sprite animation with configurable duration and looping |
| **Tilemaps** | Efficient grid rendering through a single `Tilemap` component |
| **Labels** | Multi-character text rendering through a single `Label` component |
| **State Machine** | `State` trait with `next_state()` transitions for screens, menus, and game phases |
| **Entity Builder** | Fluent API for spawning entities with any combination of components |
| **Entity Groups** | Batch lifecycle management &mdash; spawn tracked entities and despawn them all at once |
| **UI Widgets** | `Menu` with keyboard navigation, `ProgressBar`, and `word_wrap` |
| **Timers** | Single-fire and repeating timers with tick/reset/fraction queries |
| **Input** | Keyboard and mouse input with pressed/just_pressed/just_released tracking |
| **Camera** | World-space offset for scrolling and camera follow |
| **Parent Transforms** | Hierarchical positioning with `Parent` and `LocalOffset` components |
| **Command Queue** | Deferred entity spawn/despawn to avoid borrow conflicts in systems |

## Quick Start

Add ember to your project:

```toml
[dependencies]
ember = { git = "https://github.com/matthewjberger/ember" }
```

Write a game:

```rust
use ember::prelude::*;

struct MyGame {
    player: Entity,
}

impl State for MyGame {
    fn initialize(&mut self, world: &mut World) {
        world.resources.timing.target_fps = 30;
        self.player = EntityBuilder::new()
            .position(Position { column: 40.0, row: 12.0 })
            .sprite(Sprite {
                character: '@',
                foreground: TermColor::Yellow,
                background: TermColor::Black,
            })
            .spawn(world);
    }

    fn on_keyboard_input(&mut self, world: &mut World, key: KeyCode, pressed: bool) {
        if !pressed { return; }
        if let Some(position) = world.get_position_mut(self.player) {
            match key {
                KeyCode::Up => position.row -= 1.0,
                KeyCode::Down => position.row += 1.0,
                KeyCode::Left => position.column -= 1.0,
                KeyCode::Right => position.column += 1.0,
                KeyCode::Esc => world.resources.should_exit = true,
                _ => {}
            }
        }
    }
}

fn main() -> std::io::Result<()> {
    launch(Box::new(MyGame {
        player: Entity::default(),
    }))
}
```

Run it:

```bash
cargo run
```

## Examples

Ember ships with 33 example games covering a wide range of genres:

| Example | Genre | Run |
|---------|-------|-----|
| **snake** | Arcade | `cargo run --example snake` |
| **tetris** | Puzzle | `cargo run --example tetris` |
| **breakout** | Arcade | `cargo run --example breakout` |
| **pong** | Arcade | `cargo run --example pong` |
| **asteroids** | Arcade | `cargo run --example asteroids` |
| **space_invaders** | Shooter | `cargo run --example space_invaders` |
| **bullet_hell** | Shooter | `cargo run --example bullet_hell` |
| **flappy_bird** | Arcade | `cargo run --example flappy_bird` |
| **frogger** | Arcade | `cargo run --example frogger` |
| **pacman** | Arcade | `cargo run --example pacman` |
| **bomberman** | Action | `cargo run --example bomberman` |
| **platformer** | Platformer | `cargo run --example platformer` |
| **roguelike** | RPG | `cargo run --example roguelike` |
| **text_adventure** | Adventure | `cargo run --example text_adventure` |
| **wasteland** | RPG | `cargo run --example wasteland` |
| **tower_defense** | Strategy | `cargo run --example tower_defense` |
| **hex_strategy** | Strategy | `cargo run --example hex_strategy` |
| **colony** | Simulation | `cargo run --example colony` |
| **lemonade** | Simulation | `cargo run --example lemonade` |
| **chess** | Board | `cargo run --example chess` |
| **solitaire** | Card | `cargo run --example solitaire` |
| **deck_builder** | Card | `cargo run --example deck_builder` |
| **minesweeper** | Puzzle | `cargo run --example minesweeper` |
| **puzzle_2048** | Puzzle | `cargo run --example puzzle_2048` |
| **sokoban** | Puzzle | `cargo run --example sokoban` |
| **wordle** | Word | `cargo run --example wordle` |
| **typing_game** | Word | `cargo run --example typing_game` |
| **match3** | Puzzle | `cargo run --example match3` |
| **game_of_life** | Cellular Automata | `cargo run --example game_of_life` |
| **rhythm** | Rhythm | `cargo run --example rhythm` |
| **doom** | FPS | `cargo run --example doom` |
| **bouncing_balls** | Physics | `cargo run --example bouncing_balls` |
| **pathfinding_demo** | Demo | `cargo run --example pathfinding_demo` |

## Architecture

### The State Trait

Games are built by implementing the `State` trait. The engine calls your methods each frame:

```rust
trait State {
    fn title(&self) -> &str;                                          // window title
    fn initialize(&mut self, world: &mut World);                      // setup
    fn run_systems(&mut self, world: &mut World);                     // per-frame logic
    fn on_keyboard_input(&mut self, world: &mut World, key: KeyCode, pressed: bool);
    fn on_mouse_input(&mut self, world: &mut World, button: MouseButton, column: u16, row: u16, pressed: bool);
    fn on_mouse_move(&mut self, world: &mut World, column: u16, row: u16);
    fn next_state(&mut self, world: &mut World) -> Option<Box<dyn State>>; // state transitions
}
```

Return `Some(new_state)` from `next_state` to transition between screens (title, gameplay, game over, etc.).

### Components

Entities are composed from 12 built-in components, combined via bitmask constants:

| Component | Constant | Fields |
|-----------|----------|--------|
| `Position` | `POSITION` | `column: f64, row: f64` |
| `Velocity` | `VELOCITY` | `column: f64, row: f64` |
| `Sprite` | `SPRITE` | `character: char, foreground: TermColor, background: TermColor` |
| `Collider` | `COLLIDER` | `width, height, offset_column, offset_row, layer, mask` |
| `Name` | `NAME` | `String` |
| `Visibility` | `VISIBILITY` | `visible: bool` |
| `ZIndex` | `Z_INDEX` | `i32` |
| `Parent` | `PARENT` | `Entity` |
| `Label` | `LABEL` | `text: String, foreground: TermColor, background: TermColor` |
| `Tilemap` | `TILEMAP` | `width, height, cells: Vec<TilemapCell>` |
| `SpriteAnimation` | `SPRITE_ANIMATION` | `frames: Vec<char>, frame_duration, looping` |
| `LocalOffset` | `LOCAL_OFFSET` | `column: f64, row: f64` |

Spawn entities with any combination:

```rust
let entity = world.spawn_entities(POSITION | SPRITE | COLLIDER | Z_INDEX, 1)[0];
world.set_position(entity, Position { column: 10.0, row: 5.0 });
world.set_sprite(entity, Sprite { character: '#', foreground: TermColor::Red, background: TermColor::Black });
```

Or use the fluent builder:

```rust
let entity = EntityBuilder::new()
    .position(Position { column: 10.0, row: 5.0 })
    .sprite(Sprite { character: '#', foreground: TermColor::Red, background: TermColor::Black })
    .collider(Collider { width: 1, height: 1, ..Default::default() })
    .z_index(ZIndex(5))
    .spawn(world);
```

### Resources

Global state is accessible through `world.resources`:

| Resource | Description |
|----------|-------------|
| `terminal_size` | Current terminal dimensions (`columns`, `rows`) |
| `keyboard` | Key state with `is_pressed`, `is_just_pressed`, `is_just_released` |
| `mouse` | Mouse position, button state, scroll delta |
| `timing` | `delta_seconds`, `elapsed`, `frame_count`, `target_fps` |
| `camera` | World-space offset (`offset_column`, `offset_row`) |
| `should_exit` | Set to `true` to quit |
| `event_bus` | Publish/subscribe message passing |
| `command_queue` | Deferred spawn/despawn operations |

### Built-in Systems

| System | Description |
|--------|-------------|
| `movement_system(world)` | Applies `Velocity` to `Position` |
| `collision_pairs(world)` | Returns `Vec<Contact>` for all overlapping collider pairs |
| `resolve_collision(world, contact)` | Pushes both entities apart equally |
| `resolve_collision_static(world, contact, static_entity)` | Pushes only the dynamic entity |
| `parent_transform_system(world)` | Applies `Parent` position + `LocalOffset` to children |
| `cascade_despawn(world, entity)` | Recursively despawns an entity and all its children |
| `animation_system(world)` | Advances `SpriteAnimation` frames and updates sprites |

## License

Dual-licensed under MIT or Apache 2.0.
