use std::{io, path::Path};

use super::{Tape, END_POINTER_OFFSET, START};

const MAX_P81_FILENAME_LENGTH: usize = 127;

pub(super) fn program_bytes(path: &Path, bytes: &[u8]) -> io::Result<Vec<u8>> {
    let extension = path.extension().and_then(|extension| extension.to_str());
    if extension.is_some_and(|extension| extension.eq_ignore_ascii_case("p")) {
        return Ok(bytes.to_vec());
    }
    if extension.is_some_and(|extension| extension.eq_ignore_ascii_case("p81")) {
        return first_p81_program(bytes);
    }
    if extension.is_some_and(|extension| extension.eq_ignore_ascii_case("tap")) {
        validate_tap(bytes)?;
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "valid .TAP container, but direct .TAP loading is unsupported; use a ZX81 .P/.P81 image or WAV recording",
        ));
    }
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "expected a ZX81 .P or .P81 program file",
    ))
}

fn first_p81_program(bytes: &[u8]) -> io::Result<Vec<u8>> {
    let mut offset = 0;
    let mut first_program = None;
    while offset < bytes.len() {
        let filename_start = offset;
        loop {
            let Some(&byte) = bytes.get(offset) else {
                return Err(invalid_p81("unterminated filename"));
            };
            offset += 1;
            let filename_length = offset - filename_start;
            if filename_length > MAX_P81_FILENAME_LENGTH {
                return Err(invalid_p81("filename exceeds 127 bytes"));
            }
            if byte & 0x80 != 0 {
                break;
            }
        }

        if bytes.len() - offset < END_POINTER_OFFSET + 2 {
            return Err(invalid_p81("truncated program image"));
        }
        let end = usize::from(u16::from_le_bytes([
            bytes[offset + END_POINTER_OFFSET],
            bytes[offset + END_POINTER_OFFSET + 1],
        ]));
        if !(0x407d..=0x8000).contains(&end) {
            return Err(invalid_p81("invalid E_LINE address"));
        }
        let program_length = end - START;
        let Some(program_end) = offset.checked_add(program_length) else {
            return Err(invalid_p81("program length overflows the file"));
        };
        let Some(program) = bytes.get(offset..program_end) else {
            return Err(invalid_p81("truncated program image"));
        };
        validate_p81_program(program)?;
        if first_program.is_none() {
            first_program = Some(program.to_vec());
        }
        offset = program_end;
    }

    first_program.ok_or_else(|| invalid_p81("file contains no programs"))
}

fn validate_p81_program(program: &[u8]) -> io::Result<()> {
    Tape::from_p(program)
        .map_err(|error| invalid_p81(&format!("invalid program image: {error}")))?;
    let display = usize::from(u16::from_le_bytes([program[3], program[4]]));
    let end = START + program.len();
    if !(0x407d..end).contains(&display) {
        return Err(invalid_p81("invalid display-file pointer"));
    }
    Ok(())
}

fn validate_tap(bytes: &[u8]) -> io::Result<()> {
    if bytes.is_empty() {
        return Err(invalid_tap("file contains no blocks"));
    }

    let mut offset = 0;
    while offset < bytes.len() {
        if bytes.len() - offset < 2 {
            return Err(invalid_tap("truncated block length"));
        }
        let block_length = usize::from(u16::from_le_bytes([bytes[offset], bytes[offset + 1]]));
        if block_length < 2 {
            return Err(invalid_tap("block is too short for a flag and checksum"));
        }
        let Some(block_end) = offset.checked_add(2 + block_length) else {
            return Err(invalid_tap("block length overflows the file"));
        };
        let Some(block) = bytes.get(offset + 2..block_end) else {
            return Err(invalid_tap("truncated block"));
        };
        if block[0] == 0x00 && (block.len() != 19 || !(0..=3).contains(&block[1])) {
            return Err(invalid_tap("invalid Spectrum header block"));
        }
        if block.iter().fold(0, |checksum, byte| checksum ^ byte) != 0 {
            return Err(invalid_tap("block checksum mismatch"));
        }
        offset = block_end;
    }
    Ok(())
}

fn invalid_p81(message: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("invalid .P81 file: {message}"),
    )
}

fn invalid_tap(message: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("invalid .TAP file: {message}"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program_image(end: u16, display: u16) -> Vec<u8> {
        let mut bytes = vec![0; usize::from(end) - START];
        bytes[3..5].copy_from_slice(&display.to_le_bytes());
        bytes[END_POINTER_OFFSET..END_POINTER_OFFSET + 2].copy_from_slice(&end.to_le_bytes());
        bytes
    }

    fn p81_record(name: &[u8], program: &[u8]) -> Vec<u8> {
        let mut record = name[..name.len() - 1].to_vec();
        record.push(name[name.len() - 1] | 0x80);
        record.extend_from_slice(program);
        record
    }

    fn valid_tap() -> Vec<u8> {
        let mut block = vec![0; 19];
        block[0] = 0;
        block[1] = 3;
        let checksum = block.iter().fold(0, |checksum, byte| checksum ^ byte);
        block[18] = checksum;
        [
            u16::try_from(block.len()).unwrap().to_le_bytes().as_slice(),
            &block,
        ]
        .concat()
    }

    #[test]
    fn p81_extracts_program_data_and_uses_first_entry() {
        let first = program_image(0x407e, 0x407d);
        let second = program_image(0x407e, 0x407d);
        let mut bytes = p81_record(b"FIRST", &first);
        bytes.extend(p81_record(b"SECOND", &second));

        assert_eq!(
            program_bytes(Path::new("program.P81"), &bytes).unwrap(),
            first
        );
    }

    #[test]
    fn p81_requires_terminated_names_and_complete_valid_programs() {
        let program = program_image(0x407e, 0x407d);
        assert!(program_bytes(Path::new("program.p81"), b"NO TERMINATOR").is_err());
        assert!(program_bytes(
            Path::new("program.p81"),
            &p81_record(b"DEMO", &program[..20])
        )
        .is_err());

        let invalid_display = program_image(0x407e, 0x4080);
        assert!(program_bytes(
            Path::new("program.p81"),
            &p81_record(b"DEMO", &invalid_display)
        )
        .is_err());
    }

    #[test]
    fn p81_rejects_malformed_later_programs() {
        let valid = program_image(0x407e, 0x407d);
        let mut bytes = p81_record(b"FIRST", &valid);
        let mut invalid_later = p81_record(b"SECOND", &valid);
        invalid_later.pop();
        bytes.extend(invalid_later);

        assert!(program_bytes(Path::new("program.p81"), &bytes).is_err());
    }

    #[test]
    fn tap_requires_valid_block_lengths_headers_and_checksums() {
        let valid = valid_tap();
        let error = program_bytes(Path::new("program.tap"), &valid).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::Unsupported);
        assert!(error
            .to_string()
            .contains("direct .TAP loading is unsupported"));

        let mut bad_checksum = valid.clone();
        *bad_checksum.last_mut().unwrap() ^= 1;
        let error = program_bytes(Path::new("program.tap"), &bad_checksum).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(error.to_string().contains("checksum mismatch"));

        let error = program_bytes(Path::new("program.tap"), &[4, 0, 0xff]).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(error.to_string().contains("truncated block"));
    }

    #[test]
    fn p_files_remain_raw_and_other_extensions_are_rejected() {
        let bytes = program_image(0x407e, 0x407d);
        assert_eq!(
            program_bytes(Path::new("program.P"), &bytes).unwrap(),
            bytes
        );
        assert_eq!(
            program_bytes(Path::new("program.exe"), &bytes)
                .unwrap_err()
                .kind(),
            io::ErrorKind::Unsupported
        );
    }
}
