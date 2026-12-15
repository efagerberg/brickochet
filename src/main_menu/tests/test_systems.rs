use bevy::{picking, prelude::*, ui, ui_widgets};
use test_case::test_case;

use crate::main_menu::{components, systems};
use crate::states;
use crate::test_utils;

/// A test case for the button appearance system.
#[derive(Debug)]
struct ButtonTestCase {
    hovered: bool,
    pressed: bool,
    selected: bool,
    expected_color: Color,
}

fn setup_button_test(case: &ButtonTestCase) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.add_systems(Update, systems::button_system);

    let hovered = picking::hover::Hovered(case.hovered);

    app.world_mut().spawn((
        ui_widgets::Button,
        hovered,
        BackgroundColor(systems::NORMAL_BUTTON),
    ));

    let entity = {
        let mut button = app.world_mut().spawn((
            ui_widgets::Button,
            hovered,
            BackgroundColor(systems::NORMAL_BUTTON),
        ));

        if case.pressed {
            button.insert(ui::Pressed);
        }
        if case.selected {
            button.insert(components::SelectedOption);
        }

        button.id()
    };

    (app, entity)
}

#[test_case(
    ButtonTestCase {
        hovered: false,
        pressed: false,
        selected: false,
        expected_color: systems::NORMAL_BUTTON,
    };
    "idle"
)]
#[test_case(
    ButtonTestCase {
        hovered: true,
        pressed: false,
        selected: false,
        expected_color: systems::HOVERED_BUTTON,
    };
    "hovered"
)]
#[test_case(
    ButtonTestCase {
        hovered: true,
        pressed: false,
        selected: true,
        expected_color: systems::HOVERED_PRESSED_BUTTON,
    };
    "hovered and selected"
)]
#[test_case(
    ButtonTestCase {
        hovered: false,
        pressed: true,
        selected: false,
        expected_color: systems::PRESSED_BUTTON,
    };
    "pressed"
)]
#[test_case(
    ButtonTestCase {
        hovered: false,
        pressed: false,
        selected: true,
        expected_color: systems::PRESSED_BUTTON,
    };
    "selected"
)]
fn test_button_system(case: ButtonTestCase) {
    let (mut app, entity) = setup_button_test(&case);
    app.update();

    let color = app.world().get::<BackgroundColor>(entity).unwrap().0;
    assert_eq!(color, case.expected_color);
}

#[derive(Debug)]
struct MenuActionTestCase {
    action: components::MenuButtonAction,
    should_exit: bool,
    expected_game_state: states::GameState,
    expected_menu_state: states::MenuState,
}

fn setup_menu_action_test(case: &MenuActionTestCase) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        bevy::state::app::StatesPlugin,
        states::plugin,
    ));
    app.add_message::<AppExit>();

    app.world_mut()
        .resource_mut::<NextState<states::GameState>>()
        .set(states::GameState::Menu);

    let entity = app
        .world_mut()
        .spawn((ui_widgets::Button, case.action))
        .id();

    match case.action {
        components::MenuButtonAction::Play => {
            app.world_mut()
                .entity_mut(entity)
                .observe(systems::play_action);
        }
        components::MenuButtonAction::Quit => {
            app.world_mut()
                .entity_mut(entity)
                .observe(systems::quit_action);
        }
    }

    (app, entity)
}

#[test_case(
    MenuActionTestCase {
        action: components::MenuButtonAction::Play,
        should_exit: false,
        expected_game_state: states::GameState::Gameplay,
        expected_menu_state: states::MenuState::Disabled,
    };
    "activate play"
)]
#[test_case(
    MenuActionTestCase {
        action: components::MenuButtonAction::Quit,
        should_exit: true,
        expected_game_state: states::GameState::Menu,
        expected_menu_state: states::MenuState::Disabled,
    };
    "activate quit"
)]
fn test_menu_action(case: MenuActionTestCase) {
    let (mut app, entity) = setup_menu_action_test(&case);

    app.world_mut().trigger(ui_widgets::Activate { entity });

    app.update();
    app.update();

    let game_state = app.world().resource::<State<states::GameState>>();
    let menu_state = app.world().resource::<State<states::MenuState>>();

    assert_eq!(*game_state, case.expected_game_state);
    assert_eq!(*menu_state, case.expected_menu_state);

    let expected_message_count = usize::from(case.should_exit);
    test_utils::assertions::assert_message_count::<AppExit>(&app, expected_message_count);
}
