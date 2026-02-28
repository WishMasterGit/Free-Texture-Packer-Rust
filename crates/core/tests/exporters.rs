mod common;

use free_texture_packer_core::exporters::cocos2d::Cocos2dExporter;
use free_texture_packer_core::exporters::css::CssExporter;
use free_texture_packer_core::exporters::godot::GodotExporter;
use free_texture_packer_core::exporters::json_array::JsonArrayExporter;
use free_texture_packer_core::exporters::json_hash::JsonHashExporter;
use free_texture_packer_core::exporters::phaser3::Phaser3Exporter;
use free_texture_packer_core::exporters::pixi::PixiExporter;
use free_texture_packer_core::exporters::xml::XmlExporter;
use free_texture_packer_core::exporters::{self, Exporter};
use free_texture_packer_core::packer::types::{Atlas, ExportFormat, PackedSprite, Rect, Size};

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn sprite(name: &str, x: i32, y: i32, w: u32, h: u32) -> PackedSprite {
    common::make_packed_sprite(name, x, y, w, h)
}

fn rotated_sprite(name: &str, x: i32, y: i32, w: u32, h: u32) -> PackedSprite {
    PackedSprite {
        name: name.to_string(),
        frame: Rect { x, y, w, h },
        source_size: Size { w: h, h: w }, // original was h×w before rotation
        sprite_source_size: Rect {
            x: 0,
            y: 0,
            w: h,
            h: w,
        },
        rotated: true,
        trimmed: false,
        duplicate_of: None,
    }
}

fn trimmed_sprite(name: &str) -> PackedSprite {
    PackedSprite {
        name: name.to_string(),
        frame: Rect {
            x: 0,
            y: 0,
            w: 8,
            h: 8,
        },
        source_size: Size { w: 16, h: 16 },
        sprite_source_size: Rect {
            x: 4,
            y: 4,
            w: 8,
            h: 8,
        },
        rotated: false,
        trimmed: true,
        duplicate_of: None,
    }
}

fn one_atlas(sprites: Vec<PackedSprite>) -> Vec<Atlas> {
    vec![common::make_atlas(sprites, 64, 64)]
}

fn two_atlases(sprites_a: Vec<PackedSprite>, sprites_b: Vec<PackedSprite>) -> Vec<Atlas> {
    vec![
        common::make_atlas_page(sprites_a, 64, 64, 0),
        common::make_atlas_page(sprites_b, 64, 64, 1),
    ]
}

// ─── JSON Hash ────────────────────────────────────────────────────────────────

#[test]
fn json_hash_has_frames_object_and_meta_keys() {
    let atlases = one_atlas(vec![sprite("hero", 0, 0, 10, 10)]);
    let files = JsonHashExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let (_, content) = &files[0];
    let v: serde_json::Value = serde_json::from_str(content).expect("valid JSON");
    assert!(v["frames"].is_object(), "frames must be a JSON object");
    assert!(v["meta"].is_object(), "meta must be a JSON object");
}

#[test]
fn json_hash_frame_values_correct() {
    let atlases = one_atlas(vec![sprite("player", 5, 10, 20, 30)]);
    let files = JsonHashExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    let frame = &v["frames"]["player"]["frame"];
    assert_eq!(frame["x"], 5);
    assert_eq!(frame["y"], 10);
    assert_eq!(frame["w"], 20);
    assert_eq!(frame["h"], 30);
}

#[test]
fn json_hash_single_page_filename_has_no_suffix() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = JsonHashExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let (filename, _) = &files[0];
    assert_eq!(filename, "atlas.json");
}

#[test]
fn json_hash_multi_page_filenames_have_suffix() {
    let atlases = two_atlases(vec![sprite("a", 0, 0, 4, 4)], vec![sprite("b", 0, 0, 4, 4)]);
    let files = JsonHashExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    assert_eq!(files.len(), 2);
    assert_eq!(files[0].0, "atlas-0.json");
    assert_eq!(files[1].0, "atlas-1.json");
}

#[test]
fn json_hash_meta_image_matches_atlas_filename() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = JsonHashExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    assert_eq!(v["meta"]["image"], "atlas.png");
}

#[test]
fn json_hash_meta_size_correct() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = JsonHashExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    assert_eq!(v["meta"]["size"]["w"], 64);
    assert_eq!(v["meta"]["size"]["h"], 64);
}

#[test]
fn json_hash_rotated_sprite_flag() {
    let atlases = one_atlas(vec![rotated_sprite("bullet", 0, 0, 5, 10)]);
    let files = JsonHashExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    assert_eq!(v["frames"]["bullet"]["rotated"], true);
}

#[test]
fn json_hash_trimmed_sprite_flag_and_source_sizes() {
    let atlases = one_atlas(vec![trimmed_sprite("tile")]);
    let files = JsonHashExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    assert_eq!(v["frames"]["tile"]["trimmed"], true);
    assert_eq!(v["frames"]["tile"]["sourceSize"]["w"], 16);
    assert_eq!(v["frames"]["tile"]["sourceSize"]["h"], 16);
    assert_eq!(v["frames"]["tile"]["spriteSourceSize"]["x"], 4);
}

#[test]
fn json_hash_pivot_present() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = JsonHashExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    let pivot = &v["frames"]["s"]["pivot"];
    assert!(pivot.is_object());
    assert_eq!(pivot["x"], 0.5);
    assert_eq!(pivot["y"], 0.5);
}

// ─── JSON Array ───────────────────────────────────────────────────────────────

#[test]
fn json_array_frames_is_array() {
    let atlases = one_atlas(vec![sprite("a", 0, 0, 4, 4)]);
    let files = JsonArrayExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    assert!(v["frames"].is_array(), "frames must be a JSON array");
}

#[test]
fn json_array_each_entry_has_filename_field() {
    let atlases = one_atlas(vec![
        sprite("hero", 0, 0, 4, 4),
        sprite("enemy", 4, 0, 4, 4),
    ]);
    let files = JsonArrayExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    let frames = v["frames"].as_array().unwrap();
    for entry in frames {
        assert!(
            entry["filename"].is_string(),
            "each frame must have a filename"
        );
    }
}

#[test]
fn json_array_filenames_match_sprite_names() {
    let atlases = one_atlas(vec![
        sprite("alpha", 0, 0, 4, 4),
        sprite("beta", 4, 0, 4, 4),
    ]);
    let files = JsonArrayExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    let frames = v["frames"].as_array().unwrap();
    let names: Vec<&str> = frames
        .iter()
        .map(|f| f["filename"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"alpha"));
    assert!(names.contains(&"beta"));
}

#[test]
fn json_array_frame_values_correct() {
    let atlases = one_atlas(vec![sprite("s", 3, 7, 12, 15)]);
    let files = JsonArrayExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    let frame = &v["frames"][0]["frame"];
    assert_eq!(frame["x"], 3);
    assert_eq!(frame["y"], 7);
    assert_eq!(frame["w"], 12);
    assert_eq!(frame["h"], 15);
}

#[test]
fn json_array_single_page_no_suffix() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = JsonArrayExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    assert_eq!(files[0].0, "atlas.json");
}

#[test]
fn json_array_rotated_flag() {
    let atlases = one_atlas(vec![rotated_sprite("r", 0, 0, 5, 10)]);
    let files = JsonArrayExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    assert_eq!(v["frames"][0]["rotated"], true);
}

// ─── XML ─────────────────────────────────────────────────────────────────────

#[test]
fn xml_has_texture_atlas_root_element() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = XmlExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    assert!(
        files[0].1.contains("<TextureAtlas"),
        "must have TextureAtlas element"
    );
    assert!(
        files[0].1.contains("</TextureAtlas>"),
        "must close TextureAtlas"
    );
}

#[test]
fn xml_single_page_output_file_is_xml() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = XmlExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    assert_eq!(files[0].0, "atlas.xml");
}

#[test]
fn xml_subtexture_contains_name_and_coordinates() {
    let atlases = one_atlas(vec![sprite("tree", 10, 20, 30, 40)]);
    let files = XmlExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let content = &files[0].1;
    assert!(content.contains("name=\"tree\""));
    assert!(content.contains("x=\"10\""));
    assert!(content.contains("y=\"20\""));
    assert!(content.contains("width=\"30\""));
    assert!(content.contains("height=\"40\""));
}

#[test]
fn xml_imagepath_attribute_correct() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = XmlExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    assert!(files[0].1.contains("imagePath=\"atlas.png\""));
}

#[test]
fn xml_rotated_attribute_present_when_true() {
    let atlases = one_atlas(vec![rotated_sprite("r", 0, 0, 5, 10)]);
    let files = XmlExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    assert!(files[0].1.contains("rotated=\"true\""));
}

#[test]
fn xml_trimmed_attributes_present_when_trimmed() {
    let atlases = one_atlas(vec![trimmed_sprite("t")]);
    let files = XmlExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let content = &files[0].1;
    assert!(content.contains("trimmed=\"true\""));
    assert!(
        content.contains("frameX=") || content.contains("frameWidth="),
        "trimmed sprite should have frame offset attributes"
    );
}

#[test]
fn xml_multi_page_suffix() {
    let atlases = two_atlases(vec![sprite("a", 0, 0, 4, 4)], vec![sprite("b", 0, 0, 4, 4)]);
    let files = XmlExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    assert_eq!(files[0].0, "atlas-0.xml");
    assert_eq!(files[1].0, "atlas-1.xml");
}

// ─── Phaser 3 ─────────────────────────────────────────────────────────────────

#[test]
fn phaser3_has_textures_array() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = Phaser3Exporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    assert!(v["textures"].is_array());
    assert_eq!(v["textures"].as_array().unwrap().len(), 1);
}

#[test]
fn phaser3_texture_has_image_and_frames() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = Phaser3Exporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    let tex = &v["textures"][0];
    assert!(tex["image"].is_string());
    assert!(tex["frames"].is_array());
}

#[test]
fn phaser3_frame_has_filename() {
    let atlases = one_atlas(vec![sprite("knight", 0, 0, 8, 8)]);
    let files = Phaser3Exporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    let frames = v["textures"][0]["frames"].as_array().unwrap();
    assert_eq!(frames[0]["filename"], "knight");
}

#[test]
fn phaser3_frame_rect_correct() {
    let atlases = one_atlas(vec![sprite("s", 2, 3, 9, 7)]);
    let files = Phaser3Exporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    let f = &v["textures"][0]["frames"][0]["frame"];
    assert_eq!(f["x"], 2);
    assert_eq!(f["y"], 3);
    assert_eq!(f["w"], 9);
    assert_eq!(f["h"], 7);
}

#[test]
fn phaser3_has_meta_object() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = Phaser3Exporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    assert!(v["meta"].is_object());
}

// ─── Godot ────────────────────────────────────────────────────────────────────

#[test]
fn godot_has_gd_resource_header() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = GodotExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let content = &files[0].1;
    assert!(
        content.contains("[gd_resource"),
        "must have gd_resource header"
    );
}

#[test]
fn godot_output_file_is_tres() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = GodotExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    assert!(files[0].0.ends_with(".tres"));
}

#[test]
fn godot_has_ext_resource_for_atlas_image() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = GodotExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let content = &files[0].1;
    assert!(
        content.contains("[ext_resource"),
        "must reference atlas texture"
    );
    assert!(content.contains("atlas.png"));
}

#[test]
fn godot_has_sub_resource_per_sprite() {
    let atlases = one_atlas(vec![
        sprite("a", 0, 0, 4, 4),
        sprite("b", 4, 0, 4, 4),
        sprite("c", 8, 0, 4, 4),
    ]);
    let files = GodotExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let content = &files[0].1;
    let count = content.matches("[sub_resource").count();
    assert_eq!(count, 3, "one sub_resource per sprite");
}

#[test]
fn godot_region_values_present() {
    let atlases = one_atlas(vec![sprite("tile", 5, 10, 16, 8)]);
    let files = GodotExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let content = &files[0].1;
    // region = Rect2( 5, 10, 16, 8 )
    assert!(content.contains("5"), "x coord missing");
    assert!(content.contains("10"), "y coord missing");
    assert!(content.contains("16"), "width missing");
}

// ─── Cocos2d ──────────────────────────────────────────────────────────────────

#[test]
fn cocos2d_output_is_plist() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = Cocos2dExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    assert!(files[0].0.ends_with(".plist"));
}

#[test]
fn cocos2d_has_plist_xml_header() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = Cocos2dExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let content = &files[0].1;
    assert!(content.contains("<?xml"), "must have XML declaration");
    assert!(content.contains("<plist"), "must have plist element");
}

#[test]
fn cocos2d_has_frames_dict_key() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = Cocos2dExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    assert!(files[0].1.contains("<key>frames</key>"));
}

#[test]
fn cocos2d_sprite_name_as_key() {
    let atlases = one_atlas(vec![sprite("hero_idle", 0, 0, 4, 4)]);
    let files = Cocos2dExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    assert!(files[0].1.contains("<key>hero_idle</key>"));
}

#[test]
fn cocos2d_has_metadata_section() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = Cocos2dExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    assert!(files[0].1.contains("<key>metadata</key>"));
}

#[test]
fn cocos2d_texture_filename_in_metadata() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = Cocos2dExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    assert!(files[0].1.contains("atlas.png"));
}

// ─── dispatch() ───────────────────────────────────────────────────────────────

#[test]
fn dispatch_json_hash_produces_json_file() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let mut settings = common::bare_settings();
    settings.export_format = ExportFormat::JsonHash;
    let files = exporters::dispatch(&ExportFormat::JsonHash, &atlases, &settings).unwrap();
    assert!(files[0].0.ends_with(".json"));
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    assert!(v["frames"].is_object());
}

#[test]
fn dispatch_json_array_produces_array_frames() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let settings = common::bare_settings();
    let files = exporters::dispatch(&ExportFormat::JsonArray, &atlases, &settings).unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    assert!(v["frames"].is_array());
}

#[test]
fn dispatch_xml_produces_xml() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let settings = common::bare_settings();
    let files = exporters::dispatch(&ExportFormat::Xml, &atlases, &settings).unwrap();
    assert!(files[0].1.contains("<TextureAtlas"));
}

#[test]
fn dispatch_phaser3_produces_textures_array() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let settings = common::bare_settings();
    let files = exporters::dispatch(&ExportFormat::Phaser3, &atlases, &settings).unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    assert!(v["textures"].is_array());
}

#[test]
fn dispatch_godot_produces_tres() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let settings = common::bare_settings();
    let files = exporters::dispatch(&ExportFormat::Godot, &atlases, &settings).unwrap();
    assert!(files[0].0.ends_with(".tres"));
}

#[test]
fn dispatch_cocos2d_produces_plist() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let settings = common::bare_settings();
    let files = exporters::dispatch(&ExportFormat::Cocos2d, &atlases, &settings).unwrap();
    assert!(files[0].0.ends_with(".plist"));
}

// ─── CSS ─────────────────────────────────────────────────────────────────────

#[test]
fn css_output_is_css_file() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = CssExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    assert!(files[0].0.ends_with(".css"), "output file should be .css");
}

#[test]
fn css_has_class_per_sprite() {
    let atlases = one_atlas(vec![
        sprite("hero", 0, 0, 16, 16),
        sprite("enemy", 16, 0, 16, 16),
    ]);
    let files = CssExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let content = &files[0].1;
    assert!(content.contains(".hero"), "should have .hero class");
    assert!(content.contains(".enemy"), "should have .enemy class");
}

#[test]
fn css_background_position_correct() {
    let atlases = one_atlas(vec![sprite("tile", 10, 20, 32, 32)]);
    let files = CssExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let content = &files[0].1;
    assert!(
        content.contains("-10px"),
        "background-position x should be -10px"
    );
    assert!(
        content.contains("-20px"),
        "background-position y should be -20px"
    );
}

#[test]
fn css_safe_name_replaces_special_chars() {
    let atlases = one_atlas(vec![sprite("folder/sprite.png", 0, 0, 8, 8)]);
    let files = CssExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let content = &files[0].1;
    // Should replace '/' and '.' with '-'
    assert!(
        content.contains(".folder-sprite-png"),
        "special chars should be replaced: {}",
        content
    );
}

// ─── Pixi ────────────────────────────────────────────────────────────────────

#[test]
fn pixi_has_frames_object() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = PixiExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    assert!(v["frames"].is_object(), "frames must be a JSON object");
}

#[test]
fn pixi_has_animations_key() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = PixiExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    assert!(
        v.get("animations").is_some(),
        "pixi format must have animations key"
    );
    assert!(v["animations"].is_object(), "animations must be an object");
}

#[test]
fn pixi_frame_values_correct() {
    let atlases = one_atlas(vec![sprite("character", 5, 10, 20, 30)]);
    let files = PixiExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    let frame = &v["frames"]["character"]["frame"];
    assert_eq!(frame["x"], 5);
    assert_eq!(frame["y"], 10);
    assert_eq!(frame["w"], 20);
    assert_eq!(frame["h"], 30);
}

#[test]
fn pixi_output_is_json_file() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let files = PixiExporter
        .export(&atlases, &common::bare_settings())
        .unwrap();
    assert!(files[0].0.ends_with(".json"), "pixi output should be .json");
}

#[test]
fn dispatch_css_produces_css_file() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let settings = common::bare_settings();
    let files = exporters::dispatch(&ExportFormat::Css, &atlases, &settings).unwrap();
    assert!(files[0].0.ends_with(".css"));
}

#[test]
fn dispatch_pixi_produces_json_with_animations() {
    let atlases = one_atlas(vec![sprite("s", 0, 0, 4, 4)]);
    let settings = common::bare_settings();
    let files = exporters::dispatch(&ExportFormat::Pixi, &atlases, &settings).unwrap();
    let v: serde_json::Value = serde_json::from_str(&files[0].1).unwrap();
    assert!(v["animations"].is_object());
}
