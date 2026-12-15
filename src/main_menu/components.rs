use bevy::prelude::*;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuButtonAction {
    Play,
    Quit,
}

#[derive(Component)]
pub struct SelectedOption;
