//! MEP spaces from partition element records.
//!
//! Revit's own exporter writes a MEP space as `IfcSpace`, beside a room.
//! Measured on Autodesk's `Snowdon Towers Sample HVAC.rvt` (Revit 2024):
//! 134 `OST_MEPSpaces` records, 67 distinct ElementIds each framed twice,
//! every one a placed instance with a 3D box; 66 carry the same
//! `ROOM_NUMBER` / `ROOM_NAME` parameter entries a room's do; every
//! record names two Levels (base and upper limit), which the base
//! constraint resolves to the base one.
//!
//! Runs against `RVT_PROJECT_CORPUS_DIR`. Skips when the sample is absent.

use rvt::RevitFile;
use rvt::walker::{InstanceField, iter_elements};
use std::path::PathBuf;

const SAMPLE: &str = "Snowdon Towers Sample HVAC.rvt";

fn text<'a>(element: &'a rvt::walker::DecodedElement, wanted: &str) -> Option<&'a str> {
    element.fields.iter().find_map(|(name, value)| match value {
        InstanceField::String(text) if name == wanted => Some(text.as_str()),
        _ => None,
    })
}

fn has_field(element: &rvt::walker::DecodedElement, wanted: &str) -> bool {
    element.fields.iter().any(|(name, _)| name == wanted)
}

#[test]
fn snowdon_hvac_mep_spaces_are_recovered() {
    let Some(corpus) = std::env::var_os("RVT_PROJECT_CORPUS_DIR").map(PathBuf::from) else {
        eprintln!("skipping: RVT_PROJECT_CORPUS_DIR is not set");
        return;
    };
    let path = corpus.join(SAMPLE);
    if !path.is_file() {
        eprintln!("skipping: {SAMPLE} is not under RVT_PROJECT_CORPUS_DIR");
        return;
    }
    let mut rf = RevitFile::open(&path).expect("open");
    let spaces: Vec<_> = iter_elements(&mut rf)
        .expect("walk")
        .filter(|element| element.class == "Space")
        .collect();
    assert_eq!(spaces.len(), 67, "one element per MEP space");
    let named = spaces
        .iter()
        .filter(|space| text(space, "m_name").is_some() && has_field(space, "m_number"))
        .count();
    assert_eq!(named, 66, "spaces with the number and name entries");
    let with_body = spaces
        .iter()
        .filter(|space| {
            space.fields.iter().any(|(name, value)| {
                name == "m_bboxHeight"
                    && matches!(value, InstanceField::Float { value, .. } if *value > 0.0)
            })
        })
        .count();
    assert_eq!(with_body, 67, "spaces with a record box");
    let bound = spaces
        .iter()
        .filter(|space| {
            space.fields.iter().any(|(name, value)| {
                name == rvt::research::element_record_level_refs::LEVEL_REFERENCE_FIELD
                    && matches!(value, InstanceField::ElementId { .. })
            })
        })
        .count();
    assert_eq!(bound, 67, "spaces bound to a storey");

    let model = rvt::ifc::RvtDocExporter
        .export_with_diagnostics(&mut rf)
        .expect("export")
        .model;
    let ifc_spaces: Vec<_> = model
        .entities
        .iter()
        .filter_map(|entity| match entity {
            rvt::ifc::entities::IfcEntity::BuildingElement {
                ifc_type,
                property_set,
                ..
            } if ifc_type == "IFCSPACE" => Some(property_set),
            _ => None,
        })
        .collect();
    assert_eq!(ifc_spaces.len(), 67, "one IfcSpace per MEP space");
    let named_ifc = ifc_spaces
        .iter()
        .filter(|set| {
            set.as_ref().is_some_and(|set| {
                set.properties
                    .iter()
                    .any(|property| property.name == "RoomNumber")
            })
        })
        .count();
    assert_eq!(named_ifc, 66, "IfcSpace.Name from the number entry");
}
