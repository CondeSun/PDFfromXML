use base64::prelude::*;
use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::prelude::*;
use std::vec::Vec;

fn open_file(path: &str) -> Result<Vec<u8>, std::io::Error> {
    let mut f = File::open(path)?;
    let mut data: Vec<u8> = Vec::with_capacity(1000 * 1000);
    f.read_to_end(&mut data)?;
    Ok(data)
}

fn change_offset_until(data: &[u8], until: u8, offset: &mut usize) {
    //println!("Window: {}", str::from_utf8(&data[*offset..]).unwrap());

    let mut internal_offset: usize = 0;
    loop {
        if data[internal_offset] == until {
            internal_offset += 1;
            break;
        } else {
            internal_offset += 1;
        }
    }
    *offset += internal_offset;
}

fn parse_xml_candidate(store: &mut HashMap<String, String>, candidate: &[u8]) {
    let clean = |s: &str| s.replace(['"', '\n', '\r', '\t', ' ', '\'', '>', '<'], "");

    let (key, val): (String, String) = str::from_utf8(candidate)
        .unwrap()
        .split_once('=')
        .map(|(k, v)| (clean(k), clean(v)))
        .unwrap();

    store.insert(key, val);
}

fn parse_xml_block_args(data: &[u8], offset: &mut usize) -> HashMap<String, String> {
    let mut store: HashMap<String, String> = HashMap::new();
    let mut end = 0;

    change_offset_until(&data, b'>', &mut end);

    // println!(
    //     "looking at block: {}",
    //     str::from_utf8(&data[..end]).unwrap()
    // );
    for candidate in data[..end].split(|b| *b == b' ') {
        if !candidate.contains(&b'=') {
            // basic check
            continue;
        }
        parse_xml_candidate(&mut store, candidate);
    }

    dbg!(&store);

    *offset += end;
    store
}

struct Attachment<'a> {
    slice: &'a [u8],
    args: HashMap<String, String>,
}

// Opening Tag: <cbc:EmbeddedDocumentBinaryObject filename="Microsoft_Deutschland_GmbH_DE-TI2601959360.pdf" mimeCode="application/pdf">
// Closing Tag: </cbc:EmbeddedDocumentBinaryObject>
fn find_attachment_data<'a>(data: &'a [u8]) -> Option<Attachment<'a>> {
    let opening_tag = b"<cbc:EmbeddedDocumentBinaryObject";

    if opening_tag.len() >= data.len() {
        return None;
    }

    let mut offset: usize = 0;
    loop {
        let end_of_window = offset + opening_tag.len();
        if end_of_window >= data.len() {
            return None;
        }
        // println!(
        //     "Window: {}",
        //     str::from_utf8(&data[offset..end_of_window]).unwrap()
        // );
        if data[offset..end_of_window] == *opening_tag {
            println!("Found a data block!");
            // TODO: parse metadata until >
            //change_offset_until(&data[offset..], b'>', &mut offset);
            let args = parse_xml_block_args(&data[offset..], &mut offset);
            let start_data_block = offset;
            change_offset_until(&data[offset..], b'<', &mut offset);
            let end_data_block = offset - 1;

            // TODO: we could have multiple attachments, maybe look further an return an iterator
            return Some(Attachment {
                slice: &data[start_data_block..end_data_block],
                args,
            });
        }

        offset += 1;
    }
}

fn main() {
    let args = Args::parse_or_crash();

    let Ok(data) = open_file(args.file_path()) else {
        eprintln!("Error: Failed to open file!");
        std::process::exit(1);
    };

    match find_attachment_data(&data) {
        Some(attachment) => {
            let attachment_binary = BASE64_STANDARD
                .decode(attachment.slice)
                .expect("Error: Failed to decode base64 string!");
            let file_name = attachment
                .args
                .get("filename")
                .unwrap_or(args.out_file_name());
            let _ = std::fs::write(file_name, attachment_binary);
        }
        None => {
            println!("Found no valid B64 Data in XML");
            std::process::exit(0);
        }
    }
}

struct Args {
    args: Vec<String>,
}

impl Args {
    fn parse_or_crash() -> Args {
        let args: Vec<String> = env::args().collect();

        if args.len() != 3 {
            eprintln!("Usage: <xml_path> <fallback_file_name>");
            std::process::exit(1);
        }

        Args { args }
    }

    fn file_path(&self) -> &str {
        &self.args[1]
    }

    fn out_file_name(&self) -> &String {
        &self.args[2]
    }
}
