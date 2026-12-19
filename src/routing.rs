use crate::{Bindings, Chord, Event, KeyState, Match};
use std::time::{Duration, Instant};

/// Resultado da passagem pela pilha de contextos.
#[derive(Debug, PartialEq, Eq)]
pub enum Route<'a, T> {
    /// A entrada pode ser entregue ao componente com foco.
    Unhandled,
    /// Um modal ocultou os contextos abaixo dele.
    Modal,
    /// O roteador aguarda a próxima tecla da sequência.
    Pending,
    /// A sequência completou um atalho.
    Command(&'a T),
}

#[derive(Debug)]
struct Layer {
    context: String,
    modal: bool,
}

/// Pilha de contextos de atalho, com prioridade para a última camada aberta.
///
/// A camada global fica na base e não pode ser removida. Uma camada modal
/// oculta as camadas abaixo dela. Sequências parciais expiram após `timeout`
/// e são descartadas ao abrir ou fechar camadas e ao perder o foco. O roteador
/// só consome `Event::Key` com `KeyState::Press`; os demais eventos voltam como
/// [`Route::Unhandled`].
#[derive(Debug)]
pub struct Router {
    layers: Vec<Layer>,
    pending: Option<(usize, Instant, Vec<Chord>)>,
    timeout: Duration,
}

impl Router {
    /// Cria o roteador com o contexto global e o tempo limite de sequências.
    pub fn new(global: impl Into<String>, timeout: Duration) -> Self {
        Self {
            layers: vec![Layer {
                context: global.into(),
                modal: false,
            }],
            pending: None,
            timeout,
        }
    }

    /// Abre uma camada; `modal` oculta as camadas abaixo dela.
    pub fn push(&mut self, context: impl Into<String>, modal: bool) {
        self.pending = None;
        self.layers.push(Layer {
            context: context.into(),
            modal,
        });
    }

    /// Fecha a última camada. Devolve `false` se só restar a global.
    pub fn pop(&mut self) -> bool {
        if self.layers.len() == 1 {
            return false;
        }
        self.pending = None;
        self.layers.pop();
        true
    }

    /// Atalhos consultáveis até a primeira camada modal, em ordem de prioridade.
    pub fn active_contexts(&self) -> impl Iterator<Item = &str> {
        let first = self
            .layers
            .iter()
            .rposition(|layer| layer.modal)
            .unwrap_or(0);
        self.layers[first..]
            .iter()
            .rev()
            .map(|layer| layer.context.as_str())
    }

    /// Entradas efetivamente disponíveis para compor a ajuda de atalhos.
    pub fn active_shortcuts<'a, T>(&self, bindings: &'a Bindings<T>) -> Vec<(&'a [Chord], &'a T)> {
        let mut active: Vec<(&[Chord], &T)> = Vec::new();
        for context in self.active_contexts() {
            let mut local = bindings
                .entries(context)
                .filter(|(keys, _)| {
                    !active
                        .iter()
                        .any(|(higher, _)| keys.starts_with(higher) || higher.starts_with(keys))
                })
                .collect::<Vec<_>>();
            local.sort_by_cached_key(|(keys, _)| {
                keys.iter().map(Chord::to_string).collect::<Vec<_>>()
            });
            active.extend(local);
        }
        active
    }

    /// Encaminha um evento pelas camadas ativas, da mais recente à global.
    pub fn route<'b, T>(
        &mut self,
        bindings: &'b Bindings<T>,
        event: &Event,
        now: Instant,
    ) -> Route<'b, T> {
        if matches!(event, Event::Focus(false)) {
            self.pending = None;
        }
        let Event::Key(key, KeyState::Press) = event else {
            return Route::Unhandled;
        };
        if let Some((layer, time, mut sequence)) = self.pending.take()
            && now.saturating_duration_since(time) < self.timeout
        {
            sequence.push(*key);
            match bindings.resolve(&self.layers[layer].context, &sequence) {
                Match::Action(action) => return Route::Command(action),
                Match::Prefix => {
                    self.pending = Some((layer, now, sequence));
                    return Route::Pending;
                }
                Match::None => {}
            }
        }
        for (index, layer) in self.layers.iter().enumerate().rev() {
            match bindings.resolve(&layer.context, &[*key]) {
                Match::Action(action) => return Route::Command(action),
                Match::Prefix => {
                    self.pending = Some((index, now, vec![*key]));
                    return Route::Pending;
                }
                Match::None if layer.modal => return Route::Modal,
                Match::None => {}
            }
        }
        Route::Unhandled
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Key, Modifiers};

    fn chord(key: char) -> Chord {
        Chord {
            key: Key::Char(key),
            modifiers: Modifiers::default(),
        }
    }

    #[test]
    fn a_modal_hides_global_shortcuts_and_focus_resets_sequences() {
        let mut bindings = Bindings::default();
        bindings.bind("global", vec![chord('x')], "global").unwrap();
        bindings
            .bind("dialog", vec![chord('g'), chord('x')], "dialog")
            .unwrap();
        let mut router = Router::new("global", Duration::from_millis(250));
        let now = Instant::now();
        let press = |ch| Event::Key(chord(ch), KeyState::Press);
        router.push("dialog", true);
        assert_eq!(router.active_contexts().collect::<Vec<_>>(), ["dialog"]);
        assert_eq!(router.active_shortcuts(&bindings)[0].1, &"dialog");
        assert_eq!(router.route(&bindings, &press('x'), now), Route::Modal);
        assert_eq!(router.route(&bindings, &press('g'), now), Route::Pending);
        assert_eq!(
            router.route(&bindings, &press('x'), now),
            Route::Command(&"dialog")
        );
        router.route(&bindings, &press('g'), now);
        assert_eq!(
            router.route(&bindings, &press('x'), now + Duration::from_secs(1)),
            Route::Modal
        );
        router.route(&bindings, &press('g'), now);
        router.route(&bindings, &Event::Focus(false), now);
        assert_eq!(router.route(&bindings, &press('x'), now), Route::Modal);
        assert!(router.pop());
        assert_eq!(
            router.route(&bindings, &press('x'), now),
            Route::Command(&"global")
        );
    }

    #[test]
    fn sequences_expire_and_non_press_events_are_unhandled() {
        let mut bindings = Bindings::default();
        bindings
            .bind("global", vec![chord('g'), chord('g')], "top")
            .unwrap();
        let mut router = Router::new("global", Duration::from_millis(100));
        let now = Instant::now();
        let press = |ch| Event::Key(chord(ch), KeyState::Press);
        assert_eq!(router.route(&bindings, &press('g'), now), Route::Pending);
        assert_eq!(
            router.route(&bindings, &press('g'), now + Duration::from_millis(50)),
            Route::Command(&"top")
        );
        assert_eq!(router.route(&bindings, &press('g'), now), Route::Pending);
        assert_eq!(
            router.route(&bindings, &press('g'), now + Duration::from_millis(150)),
            Route::Pending,
            "a sequência expirada recomeça com a tecla atual"
        );
        for event in [
            Event::Key(chord('g'), KeyState::Repeat),
            Event::Key(chord('g'), KeyState::Release),
            Event::Text("g".into()),
            Event::Paste("gg".into()),
        ] {
            assert_eq!(router.route(&bindings, &event, now), Route::Unhandled);
        }
        assert!(!Router::new("global", Duration::ZERO).pop());
    }

    #[test]
    fn upper_layers_shadow_lower_shortcuts_in_help() {
        let mut bindings = Bindings::default();
        bindings.bind("global", vec![chord('q')], "sair").unwrap();
        bindings.bind("global", vec![chord('h')], "ajuda").unwrap();
        bindings.bind("lista", vec![chord('q')], "fechar").unwrap();
        let mut router = Router::new("global", Duration::from_secs(1));
        router.push("lista", false);
        assert_eq!(
            router.active_contexts().collect::<Vec<_>>(),
            ["lista", "global"]
        );
        let help = router
            .active_shortcuts(&bindings)
            .into_iter()
            .map(|(_, command)| *command)
            .collect::<Vec<_>>();
        assert_eq!(help, ["fechar", "ajuda"]);
        assert_eq!(
            router.route(
                &bindings,
                &Event::Key(chord('q'), KeyState::Press),
                Instant::now()
            ),
            Route::Command(&"fechar")
        );
    }
}
