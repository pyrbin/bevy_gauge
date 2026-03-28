pub mod attribute_id;
pub mod attributes;
pub mod attributes_mut;
pub mod commands;
pub mod context;
pub mod derived;
pub mod expr;
pub mod graph;
pub mod instant;
pub mod modifier;
pub mod modifier_set;
pub mod node;
pub mod plugin;
pub mod requirements;
pub mod tags;
pub mod writer;

#[doc(hidden)]
pub mod macros;

// Re-export proc macros at crate root for reliable resolution in dependents
pub use bevy_gauge_macros::{AttributeComponent, define_tags};

pub mod prelude {
    pub use bevy_gauge_macros::{AttributeComponent, define_tags};

    pub use crate::{
        attributes,
        attributes::Attributes,
        attributes_mut::AttributesMut,
        commands::AttributeCommandsExt,
        derived::{
            AttributeDerived,
            AttributeDerivedSet,
            AttributesAppExt,
            WriteBack,
            WriteBackSet,
        },
        expr::{CompileError, Expr},
        instant,
        instant::{AttributeQueries, EvaluatedInstantEntry, InstantExt, InstantModifierSet},
        mod_set,
        modifier::Modifier,
        modifier_set::{AttributeInitializer, ModifierSet, ModifierValue},
        node::ReduceFn,
        plugin::AttributesPlugin,
        register_derived,
        register_write_back,
        requirements::AttributeRequirements,
        requires,
        tags::{TagMask, TagResolver},
        writer::{AttributeWriter, BoundAttributesMut},
    };
}
