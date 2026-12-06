//! The tile name band: a text box above each tile column, lined up with that
//! tile and scrolled with the atlas, for naming the tiles an export writes.
//!
//! The boxes are a view of `AtlasDocument::tile_names`. Typing emits a
//! [`SetTileNameRequested`]; a name that changes any other way is written back
//! into its box, unless that box is the one being typed into.

use bevy::feathers::controls::{FeathersTextInput, FeathersTextInputContainer};
use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::text::{EditableText, TextEdit, TextEditChange};

use crate::atlas::AtlasDocument;
use crate::canvas_view::{CanvasView, CanvasViewUpdate};
use crate::config::{SIDEBAR_WIDTH, STATUS_BACKGROUND, TILE_NAME_BAR_HEIGHT, TILE_NAME_GAP};
use crate::document::{DocumentEdit, SetTileNameRequested};
use crate::file_io::DocumentLoad;

#[derive(Component)]
struct TileNameBand;

#[derive(Component, Debug, Clone, Copy)]
struct TileNameBox {
    tile: u32,
}

const TILE_NAME_BAND_Z: i32 = -1;

pub struct TileLabelsPlugin;

impl Plugin for TileLabelsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_name_band.after(DocumentLoad))
            .add_systems(
                Update,
                (
                    rebuild_name_boxes,
                    place_name_boxes,
                    sync_name_boxes,
                    release_focus_on_confirm,
                )
                    .chain()
                    .after(DocumentEdit)
                    .after(CanvasViewUpdate),
            );
    }
}

fn spawn_name_band(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(SIDEBAR_WIDTH),
            right: px(0),
            top: px(0),
            height: px(TILE_NAME_BAR_HEIGHT),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(STATUS_BACKGROUND),
        GlobalZIndex(TILE_NAME_BAND_Z),
        TileNameBand,
    ));
}

fn name_box() -> impl Scene {
    bsn! {
        @FeathersTextInputContainer
        Node {
            position_type: PositionType::Absolute,
            top: px((TILE_NAME_BAR_HEIGHT - 24.0) / 2.0),
        }
        Children [
            @FeathersTextInput {}
            on(on_name_edited)
        ]
    }
}

fn rebuild_name_boxes(
    mut commands: Commands,
    document: Res<AtlasDocument>,
    bands: Query<Entity, With<TileNameBand>>,
    boxes: Query<Entity, With<TileNameBox>>,
) {
    let Ok(band) = bands.single() else { return };
    if boxes.iter().count() == document.width_in_tiles as usize {
        return;
    }

    for entity in &boxes {
        commands.entity(entity).despawn();
    }
    for tile in 0..document.width_in_tiles {
        commands
            .spawn_scene(name_box())
            .insert((ChildOf(band), TileNameBox { tile }));
    }
}

fn place_name_boxes(
    view: Res<CanvasView>,
    document: Res<AtlasDocument>,
    mut boxes: Query<(&TileNameBox, &mut Node)>,
) {
    let tile_width = document.tile_size as f32 * view.pixel_scale;
    for (name_box, mut node) in &mut boxes {
        let left = px(
            view.tile_screen_left(name_box.tile, document.tile_size) - SIDEBAR_WIDTH
                + TILE_NAME_GAP / 2.0,
        );
        let width = px((tile_width - TILE_NAME_GAP).max(0.0));
        if node.left != left || node.width != width {
            node.left = left;
            node.width = width;
        }
    }
}

fn sync_name_boxes(
    document: Res<AtlasDocument>,
    focus: Res<InputFocus>,
    boxes: Query<(&TileNameBox, &Children)>,
    mut inputs: Query<(Entity, &mut EditableText), With<FeathersTextInput>>,
) {
    for (name_box, children) in &boxes {
        let Some(name) = document.tile_names.get(name_box.tile as usize) else {
            continue;
        };
        for &child in children {
            let Ok((entity, mut text)) = inputs.get_mut(child) else {
                continue;
            };
            if focus.get() == Some(entity) || !text.pending_edits.is_empty() {
                continue;
            }
            if text.value() != name.as_str() {
                text.queue_edit(TextEdit::SelectAll);
                text.queue_edit(TextEdit::Insert(name.as_str().into()));
            }
        }
    }
}

fn release_focus_on_confirm(
    keys: Res<ButtonInput<KeyCode>>,
    mut focus: ResMut<InputFocus>,
    inputs: Query<(), With<FeathersTextInput>>,
) {
    let confirmed = keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Escape);
    if confirmed && focus.get().is_some_and(|entity| inputs.contains(entity)) {
        focus.clear();
    }
}

fn on_name_edited(
    change: On<TextEditChange>,
    inputs: Query<(&EditableText, &ChildOf)>,
    boxes: Query<&TileNameBox>,
    document: Res<AtlasDocument>,
    mut requests: MessageWriter<SetTileNameRequested>,
) {
    let Ok((text, parent)) = inputs.get(change.event_target()) else {
        return;
    };
    let Ok(name_box) = boxes.get(parent.parent()) else {
        return;
    };
    if let Some(request) = name_request(&document, name_box.tile, &text.value().to_string()) {
        requests.write(request);
    }
}

fn name_request(document: &AtlasDocument, tile: u32, typed: &str) -> Option<SetTileNameRequested> {
    (document.tile_names.get(tile as usize).map(String::as_str) != Some(typed)).then(|| {
        SetTileNameRequested {
            tile,
            name: typed.to_string(),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_into_a_box_names_its_tile() {
        let document = AtlasDocument::with_dimensions(4, 3, 1);
        let request = name_request(&document, 2, "water").unwrap();
        assert_eq!((request.tile, request.name.as_str()), (2, "water"));
    }

    #[test]
    fn an_edit_that_leaves_the_name_as_it_is_requests_nothing() {
        let mut document = AtlasDocument::with_dimensions(4, 3, 1);
        document.set_tile_name(1, "grass");
        assert!(name_request(&document, 1, "grass").is_none());
    }

    #[test]
    fn clearing_a_box_unnames_its_tile() {
        let mut document = AtlasDocument::with_dimensions(4, 3, 1);
        document.set_tile_name(0, "grass");
        let request = name_request(&document, 0, "").unwrap();
        assert_eq!(request.name, "");
    }
}
