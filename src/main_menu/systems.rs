use bevy::{color::palettes::css, picking::hover, prelude::*, ui, ui_widgets};

use crate::{main_menu::components, states};

pub const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
pub const HOVERED_BUTTON: Color = Color::srgb(0.25, 0.25, 0.25);
pub const HOVERED_PRESSED_BUTTON: Color = Color::srgb(0.25, 0.65, 0.25);
pub const PRESSED_BUTTON: Color = Color::srgb(0.35, 0.75, 0.35);

type MenuButtonQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static hover::Hovered,
        Has<ui::Pressed>,
        &'static mut BackgroundColor,
        Option<&'static components::SelectedOption>,
    ),
    With<ui_widgets::Button>,
>;

pub fn button_system(mut menu_button_query: MenuButtonQuery) {
    for (hovered, pressed, mut background_color, selected) in &mut menu_button_query {
        *background_color = match (hovered.get(), pressed, selected.is_some()) {
            (_, true, _) => PRESSED_BUTTON.into(),
            (true, false, true) => HOVERED_PRESSED_BUTTON.into(),
            (false, false, true) => PRESSED_BUTTON.into(),
            (true, false, false) => HOVERED_BUTTON.into(),
            (false, false, false) => NORMAL_BUTTON.into(),
        };
    }
}

pub fn menu_setup(mut commands: Commands, mut menu_state: ResMut<NextState<states::MenuState>>) {
    commands.spawn((
        Camera2d,
        bevy_inspector_egui::bevy_egui::PrimaryEguiContext,
        DespawnOnExit(states::GameState::Menu),
    ));
    menu_state.set(states::MenuState::Main);
}

pub(super) fn quit_action(
    _activate: On<ui_widgets::Activate>,
    mut app_exit_writer: MessageWriter<AppExit>,
) {
    app_exit_writer.write(AppExit::Success);
}

pub(super) fn play_action(
    _activate: On<ui_widgets::Activate>,
    mut menu_state: ResMut<NextState<states::MenuState>>,
    mut game_state: ResMut<NextState<states::GameState>>,
) {
    game_state.set(states::GameState::Gameplay);
    menu_state.set(states::MenuState::Disabled);
}

const TEXT_COLOR: Color = Color::srgb(0.9, 0.9, 0.9);

pub fn menu_ui_setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    let button_node = Node {
        width: px(300),
        height: px(65),
        margin: UiRect::all(px(20)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    };

    let button_icon_node = Node {
        width: px(30),
        position_type: PositionType::Absolute,
        left: px(10),
        ..default()
    };

    let button_text_font = TextFont {
        font_size: FontSize::Px(33.0),
        ..default()
    };

    let right_icon = asset_server.get_handle("textures/icons/right.png").unwrap();
    let exit_icon = asset_server
        .get_handle("textures/icons/exitRight.png")
        .unwrap();

    commands.spawn((
        DespawnOnExit(states::MenuState::Main),
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(css::CRIMSON.into()),
            children![
                (
                    Text::new("Brickochet"),
                    TextFont {
                        font_size: FontSize::Px(67.0),
                        ..default()
                    },
                    TextColor(TEXT_COLOR),
                    Node {
                        margin: UiRect::all(px(50)),
                        ..default()
                    },
                ),
                (
                    ui_widgets::Button,
                    hover::Hovered::default(),
                    button_node.clone(),
                    BackgroundColor(NORMAL_BUTTON),
                    components::MenuButtonAction::Play,
                    ui_widgets::observe(play_action),
                    children![
                        (ImageNode::new(right_icon), button_icon_node.clone()),
                        (
                            Text::new("New Game"),
                            button_text_font.clone(),
                            TextColor(TEXT_COLOR),
                        ),
                    ]
                ),
                (
                    ui_widgets::Button,
                    hover::Hovered::default(),
                    button_node,
                    BackgroundColor(NORMAL_BUTTON),
                    components::MenuButtonAction::Quit,
                    ui_widgets::observe(quit_action),
                    children![
                        (ImageNode::new(exit_icon), button_icon_node),
                        (Text::new("Quit"), button_text_font, TextColor(TEXT_COLOR),),
                    ]
                ),
            ]
        )],
    ));
}
