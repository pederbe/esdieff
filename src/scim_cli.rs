//! The local SCIM Device association check.
use crate::{Format, cli_style::ColorMode, usage};
use esdieff::{ScimEdition, ScimRequest};
use std::ffi::{OsStr, OsString};
use std::path::Path;

type Error = (u8, String);

pub(crate) fn run(args: &[OsString], color: &mut ColorMode) -> Result<u8, Error> {
    let mut edition = None;
    let mut device = None;
    let mut format = Format::Human;
    let mut inputs = Vec::new();
    let mut metadata = 0usize;
    let mut help = false;
    let mut literal = false;
    let mut index = 1;
    while let Some(value) = args.get(index) {
        index += 1;
        if !literal && value == "--" {
            literal = true;
            continue;
        }
        if !literal && color.consume(value, args, &mut index)? {
            continue;
        }
        match if literal { None } else { value.to_str() } {
            Some("--help" | "-h") => help = true,
            Some(flag @ ("--edition" | "--device" | "--format")) => {
                let value = args.get(index).ok_or_else(|| crate::missing_value(flag))?;
                index += 1;
                metadata = metadata.saturating_add(value.as_encoded_bytes().len());
                match flag {
                    "--edition" if edition.is_none() => {
                        edition = Some(
                            value
                                .to_str()
                                .ok_or_else(|| usage("--edition must be UTF-8"))?
                                .parse::<ScimEdition>()
                                .map_err(usage)?,
                        );
                    }
                    "--device" if device.is_none() => device = Some(Path::new(value)),
                    "--format" => format = crate::format(value, &[Format::Human, Format::Json])?,
                    _ => return Err(crate::duplicate_option(flag)),
                }
            }
            Some(value) if value.starts_with('-') => {
                return Err(crate::unknown_input_option(OsStr::new(value)));
            }
            _ => {
                if inputs.len() >= 255 {
                    return Err(usage("too many source inputs"));
                }
                metadata = metadata.saturating_add(value.as_encoded_bytes().len());
                inputs.push(value.as_os_str());
            }
        }
    }
    if help {
        return crate::emit_help(*color, Some("scim"));
    }
    let edition = edition.ok_or_else(|| usage("scim requires --edition draft-13"))?;
    let device = device.ok_or_else(|| usage("scim requires --device FILE"))?;
    if device.as_os_str() == "-" || inputs.contains(&OsStr::new("-")) {
        return Err(usage("scim requires local file paths"));
    }
    if inputs.is_empty() {
        return Err(usage("at least one explicit model input is required"));
    }
    if metadata > 1024 * 1024 {
        return Err(usage("input paths and selectors exceed 1 MiB"));
    }
    let catalogue = crate::acquire(&inputs, None)?;
    let result = catalogue
        .check_scim(ScimRequest::file(edition, device))
        .map_err(usage)?;
    let report = match format {
        Format::Json => result.to_json(),
        Format::Human => result.to_human_with_style(crate::human_style(*color)),
        _ => unreachable!("SCIM accepts human and JSON reports"),
    };
    crate::emit_report(&report)?;
    Ok(result.disposition().exit_code())
}
