/// Create a [`ModifierSet`](crate::modifier_set::ModifierSet) from a set
/// of attribute definitions.
///
/// # Syntax
///
/// ```ignore
/// mod_set! {
///     "AttributeName" => value,                         // string literal
///     STAT_KEY => value,                                // any Deref<Target=str>
///     "AttributeName" [TAG_EXPR] => value,              // tagged (literal only)
/// }
/// ```
///
/// - **`attribute`** can be a string literal or any expression whose `&` form
///   coerces to `&str` (e.g. a `StatKey` newtype with `Deref<Target=str>`).
/// - **`value`** can be an `f32` literal (becomes a flat modifier) or a
///   `&str` / string literal (becomes an expression modifier compiled at
///   apply time).
/// - **`TAG_EXPR`** is any Rust expression that evaluates to a [`TagMask`].
///   Tagged entries require string literal attribute names.
///
/// # Example
///
/// ```ignore
/// let buff = mod_set! {
///     "Damage.Increased" => 0.25,
///     "Damage.Added" [FIRE | MELEE] => 10.0,
///     "Health" => "Strength * 2.0",
/// };
/// buff.apply(entity, &mut attributes);
/// ```
#[macro_export]
macro_rules! mod_set {
    // Internal arms must precede the entry point so `@munch` tokens aren't
    // swallowed by the catch-all `{ $($tt:tt)* }`. Tagged (literal) arms must
    // precede untagged (expr) arms because `$attr:expr` would greedily consume
    // `"attr"[tag]` as an indexing expression.

    (@munch $set:ident;) => {};

    (@munch $set:ident; $attr:literal [ $tag:expr ] => $val:expr, $($rest:tt)*) => {
        $set.add_tagged($attr, $val, $tag);
        $crate::mod_set!(@munch $set; $($rest)*);
    };
    // Internal: tagged entry (last, no trailing comma)
    (@munch $set:ident; $attr:literal [ $tag:expr ] => $val:expr) => {
        $set.add_tagged($attr, $val, $tag);
    };

    // Internal: untagged entry (with trailing comma)
    (@munch $set:ident; $attr:expr => $val:expr, $($rest:tt)*) => {
        $set.add(&$attr, $val);
        $crate::mod_set!(@munch $set; $($rest)*);
    };
    // Internal: untagged entry (last, no trailing comma)
    (@munch $set:ident; $attr:expr => $val:expr) => {
        $set.add(&$attr, $val);
    };

    // Entry point (must be last — @munch arms above take priority)
    { $($tt:tt)* } => {{
        let mut _set = $crate::modifier_set::ModifierSet::new();
        $crate::mod_set!(@munch _set; $($tt)*);
        _set
    }};
}

/// Create an [`AttributeInitializer`](crate::modifier_set::AttributeInitializer) component
/// from a set of attribute definitions.
///
/// Spawn this alongside [`Attributes`](crate::attributes::Attributes) to
/// have the modifiers automatically applied on spawn.
///
/// Uses the same syntax as [`mod_set!`] — this is just a convenience wrapper
/// that returns an `AttributeInitializer` instead of a bare `ModifierSet`.
///
/// # Example
///
/// ```ignore
/// commands.spawn((
///     Attributes::new(),
///     attributes! {
///         "Strength" => 50.0,
///         DAMAGE => 20.0,
///     },
/// ));
/// ```
#[macro_export]
macro_rules! attributes {
    { $($tt:tt)* } => {
        $crate::modifier_set::AttributeInitializer::new($crate::mod_set!{ $($tt)* })
    };
}
