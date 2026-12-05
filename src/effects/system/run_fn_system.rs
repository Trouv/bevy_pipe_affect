use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::prelude::*;

/// Type alias for the single-parameter, effect-producing, no-input system in [`RunFnSystem`].
pub type BoxedRunFnSystemSystem<P, E> =
    Box<dyn SystemParamFunction<fn(P) -> E, In = (), Param = (P,), Out = E>>;

/// [`Effect`] that runs an effect-producing function system and causes its effect.
///
/// Especially useful for accessing system parameters while returning effects in closures, like when
/// using [`QueryMapAnd`] or [`MessagesReadAnd`].
/// Without [`RunFnSystem`], you need them as system parameters on your "outer" system (outside of
/// the closure), and potentially need to clone the data for the closure to capture it safely.
/// With [`RunFnSystem`], the system parameter is only accessed within the closure, and does not
/// need to be captured.
///
/// Can be constructed with [`run_fn_system`].
///
/// # Limitations
/// The system must be a function system with only one parameter.
/// However, that parameter can be a tuple of parameters.
///
/// # Contrast with bevy one-shot systems
/// Systems having systems as a side-effect may sound similar to bevy one-shot systems.
/// However, the system in `RunFnSystem` is ran when the effect is applied (in the `affect` system),
/// and doesn't need exclusive access in the world.
/// In contrast, bevy one-shot systems...
/// - ran with `World::run_system_cached` require that system has access to the entire world.
/// - ran with `Commands::run_system_cached` aren't run until the next `ApplyDeferred`.
///
/// # Example
/// ```
/// use bevy::prelude::*;
/// use bevy_pipe_affect::prelude::*;
///
/// #[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Component)]
/// # #[derive(proptest_derive::Arbitrary)]
/// struct Player;
///
/// #[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Resource)]
/// # #[derive(proptest_derive::Arbitrary)]
/// struct TurnsRemaining(u8);
///
/// /// Pure system ran conditionally as a `RunFnSystem` effect in `game_over_pure`.
/// fn despawn_players_pure(players: Query<Entity, With<Player>>) -> Vec<EntityCommandDespawn> {
///     players.iter().map(entity_command_despawn).collect()
/// }
///
/// /// Pure system using effects
/// fn game_over_pure(
///     turns_remaining: Res<TurnsRemaining>,
/// ) -> Option<RunFnSystem<Query<'static, 'static, Entity, With<Player>>, Vec<EntityCommandDespawn>>> {
///     (turns_remaining.0 == 0).then_some(run_fn_system(despawn_players_pure))
/// }
///
/// /// Impure function used conditionally in `game_over_impure`
/// fn despawn_players_impure(players: Query<Entity, With<Player>>, mut commands: Commands) {
///     for player_entity in players {
///         commands.entity(player_entity).despawn()
///     }
/// }
///
/// /// Equivalent impure system
/// fn game_over_impure(
///     turns_remaining: Res<TurnsRemaining>,
///     players: Query<Entity, With<Player>>,
///     mut commands: Commands,
/// ) {
///     if turns_remaining.0 == 0 {
///         despawn_players_impure(players, commands);
///     }
/// }
/// #
/// # use proptest::prelude::*;
/// #
/// # fn app_setup(
/// #     component_table: Vec<Option<Player>>,
/// #     starting_turns: u8,
/// #     mut turns_spent_per_update: Vec<u8>,
/// # ) -> App {
/// #     let mut app = App::new();
/// #     app.insert_resource(TurnsRemaining(starting_turns));
/// #
/// #     component_table.into_iter().for_each(|player| {
/// #         let mut entity = app.world_mut().spawn_empty();
/// #         if let Some(player) = player {
/// #             entity.insert(player);
/// #         }
/// #     });
/// #
/// #     app.add_systems(
/// #         PreUpdate,
/// #         (move || {
/// #             turns_spent_per_update.pop().map(move |turns_spent| {
/// #                 res_set_with(move |turns_remaining: &TurnsRemaining| {
/// #                     TurnsRemaining(turns_remaining.0.saturating_sub(turns_spent))
/// #                 })
/// #             })
/// #         })
/// #         .pipe(affect),
/// #     );
/// #
/// #     app
/// # }
/// #
/// # fn test_state(world: &mut World) -> Vec<(Entity, Option<&Player>)> {
/// #     let mut query = world.query::<(Entity, Option<&Player>)>();
/// #     query.iter(world).collect()
/// # }
/// #
/// # proptest! {
/// #     fn main(
/// #         component_table in proptest::collection::vec(any::<Option<Player>>(), 1..64),
/// #         starting_turns: u8,
/// #         turns_spent_per_update: Vec<u8>)
/// #     {
/// #         let mut pure_app = app_setup(component_table.clone(), starting_turns, turns_spent_per_update.clone());
/// #         pure_app.add_systems(Update, game_over_pure.pipe(affect));
/// #
/// #         let mut impure_app = app_setup(component_table.clone(), starting_turns, turns_spent_per_update.clone());
/// #         impure_app.add_systems(Update, game_over_impure);
/// #
/// #         for _ in 0..turns_spent_per_update.len() + 1 {
/// #             prop_assert_eq!(test_state(pure_app.world_mut()), test_state(impure_app.world_mut()));
/// #             pure_app.update();
/// #             impure_app.update();
/// #         }
/// #     }
/// # }
/// ```
#[derive(derive_more::Debug)]
pub struct RunFnSystem<P, E>
where
    P: SystemParam + 'static,
    E: Effect + 'static,
{
    /// The system that may cause another effect.
    #[debug("{0} -> {1}", std::any::type_name::<P>(), std::any::type_name::<E>())]
    pub system: BoxedRunFnSystemSystem<P, E>,
}

/// Construct a new [`RunFnSystem`] [`Effect`].
pub fn run_fn_system<S, P, E>(system: S) -> RunFnSystem<P, E>
where
    S: SystemParamFunction<fn(P) -> E, In = (), Param = (P,), Out = E>,
    P: SystemParam + 'static,
    E: Effect + 'static,
{
    RunFnSystem {
        system: Box::new(system),
    }
}

impl<P, E> Effect for RunFnSystem<P, E>
where
    P: SystemParam + 'static,
    E: Effect + 'static,
{
    type MutParam = ParamSet<'static, 'static, ((P,), E::MutParam)>;

    fn affect(mut self, param: &mut <Self::MutParam as SystemParam>::Item<'_, '_>) {
        let effect = self.system.run((), param.p0());

        effect.affect(&mut param.p1());
    }
}
