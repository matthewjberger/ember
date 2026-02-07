pub mod animation;
pub mod ecs;
pub mod entity_builder;
pub mod group;
pub mod input;
pub mod particles;
pub mod pathfinding;
pub mod render;
pub mod run;
pub mod systems;
pub mod timer;
pub mod tween;
pub mod ui;

pub mod prelude {
    pub use crate::animation::animation_system;
    pub use crate::ecs::commands::{CommandQueue, WorldCommand};
    pub use crate::ecs::components::*;
    pub use crate::ecs::events::{EventBus, InputEvent, Message};
    pub use crate::ecs::resources::*;
    pub use crate::ecs::world::*;
    pub use crate::entity_builder::EntityBuilder;
    pub use crate::group::EntityGroup;
    pub use crate::particles::{ParticleConfig, ParticleEmitter};
    pub use crate::pathfinding::astar;
    pub use crate::render::{Cell, Renderer};
    pub use crate::run::{launch, State};
    pub use crate::systems::{cascade_despawn, collision_pairs, movement_system, parent_transform_system, resolve_collision, resolve_collision_static, Contact};
    pub use crate::timer::Timer;
    pub use crate::tween::{Easing, Tween};
    pub use crate::ui::{word_wrap, Menu, MenuColors, ProgressBar, ProgressBarColors};
    pub use crossterm::event::KeyCode;
    pub use freecs::Entity;
}
