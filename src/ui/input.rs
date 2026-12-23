use bevy::prelude::*;
use bevy::window::*;

use crate::objects::hero;

use crate::KeyCode::Escape;

/// Pause and unpause state. A click starts playing, Escape toggles.
pub fn toggle_pause(
    cursor: Single<&mut CursorOptions, With<PrimaryWindow>>,
    mut hero: Single<&mut hero::definition::Hero, With<hero::definition::Hero>>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    keys: Res<ButtonInput<KeyCode>>,
    click: Res<ButtonInput<MouseButton>>,
) {
    let clicked = click.just_pressed(MouseButton::Left);
    let escaped = keys.just_pressed(Escape);

    if clicked {
        hero.paused = false;
    } else if escaped {
        hero.paused = !hero.paused;
    }

    // Only grab the mouse on a click or key press.
    // Browsers refuse if they're asked every frame.
    if clicked || escaped {
        match hero.paused {
            true => pause(cursor),
            false => play(cursor),
        }
    }

    if !hero.paused {
        let center = window_center(&window);
        window.set_cursor_position(Some(center));
    }
}
/// Actions to do if paused.
fn pause(mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>) {
    cursor.grab_mode = CursorGrabMode::None;
    cursor.visible = true;
}
/// Actions to do if unpaused
fn play(mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>) {
    cursor.grab_mode = CursorGrabMode::Locked;
    cursor.visible = false;
}

/// Returns the center of the window.
fn window_center(window: &Window) -> Vec2 {
    Vec2::new(window.width() / 2.0, window.height() / 2.0)
}
