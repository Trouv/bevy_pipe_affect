use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::prelude::*;

/// [`Effect`] that runs an effect-producing function system and causes its effect.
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
/// fn game_over_pure(turns_remaining: Res<TurnsRemaining>) -> Option<RunFnSystem<Query<'static, 'static,
/// Entity, With<Player>>, Vec<EntityCommandDespawn>>> {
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
/// fn game_over_impure(turns_remaining: Res<TurnsRemaining>, players: Query<Entity, With<Player>>,
/// mut commands: Commands) {
///     if turns_remaining.0 == 0 {
///         despawn_players_impure(players, commands);
///     }
/// }
/// ```
#[derive(derive_more::Debug)]
pub struct RunFnSystem<P, E>
where
    P: SystemParam + 'static,
    E: Effect + 'static,
{
    /// The system that may cause another effect.
    #[debug("{0} -> {1}", std::any::type_name::<P>(), std::any::type_name::<E>())]
    pub system: Box<dyn SystemParamFunction<fn(P) -> E, In = (), Param = (P,), Out = E>>,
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
