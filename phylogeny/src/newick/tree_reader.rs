// Tree reader has to read a file with newick trees in it, separated by (;)
// and yeild a Vec<u8> which represents a possibly valid newick tree

use std::io::{BufRead, Error, ErrorKind};

pub struct TreeReader<R: BufRead> {
    reader: R,
    scratch: Vec<u8>, // emit a tree as Vec<u8>
    errored: bool,
}

impl<R: BufRead> TreeReader<R> {
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            scratch: vec![],
            errored: false,
        }
    }
}

impl<R: BufRead> Iterator for TreeReader<R> {
    type Item = std::io::Result<Vec<u8>>;

    fn next(&mut self) -> Option<Self::Item> {
        // strictly to avoid any further reading after encountering an Err
        if self.errored {
            return None;
        }
        let mut in_comment = false; // this is to track if we are within a comment ([])
        let mut in_quotes = false; // this is to track if we are within quotes ('')

        loop {
            let buffer = match self.reader.fill_buf() {
                Ok(buf) => buf,
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => {
                    self.scratch.clear();
                    self.errored = true;
                    return Some(Err(e));
                }
            };
            let mut consumed_amt = 0;
            let mut flush = false;
            let buffer_len = buffer.len();

            if buffer.is_empty() && self.scratch.is_empty() {
                return None; // reached EOF 
            }

            if buffer.is_empty() && !self.scratch.is_empty() {
                self.scratch.clear();
                self.errored = true;
                return Some(Err(Error::new(
                    ErrorKind::InvalidData,
                    "Unterminated or incomplete newick tree present in the file".to_string(),
                )));
            }

            while consumed_amt < buffer_len {
                let b = buffer[consumed_amt];
                consumed_amt += 1;
                if in_quotes {
                    self.scratch.push(b);
                    if matches!(b, b'\'') {
                        in_quotes = false;
                    }
                } else if in_comment {
                    self.scratch.push(b);
                    if matches!(b, b']') {
                        in_comment = false;
                    }
                } else {
                    if b.is_ascii_whitespace() {
                        continue;
                    }

                    self.scratch.push(b);

                    match b {
                        b'\'' => in_quotes = true,
                        b'[' => in_comment = true,
                        b';' => {
                            flush = true;
                        }
                        _ => {}
                    };

                    if flush {
                        break;
                    }
                }
            }
            self.reader.consume(consumed_amt);
            if flush {
                return Some(Ok(std::mem::take(&mut self.scratch)));
            }
        }
    }
}

#[cfg(test)]
mod tree_reader_tests {
    use std::{fs::File, io::BufReader};

    use super::*;

    fn get_output_vec(path: String) -> Vec<Vec<u8>> {
        let file_reader = File::open(path).unwrap();
        let tree_reader = TreeReader::new(BufReader::new(file_reader));
        tree_reader.collect::<Result<_, _>>().unwrap()
    }

    #[test]
    fn test_splitting_valid_trees() {
        let path = format!("{}/tests/data/valid_trees.nw", env!("CARGO_MANIFEST_DIR"));
        let output = get_output_vec(path);
        assert_eq!(output[0], b"(,,(,));".to_vec());
        assert_eq!(output[1], b"(A,B,(C,D));".to_vec());
        assert_eq!(output[2], b"(A,B,(C,D)E)F;".to_vec());
        assert_eq!(output[3], b"(:0.1,:0.2,(:0.3,:0.4):0.5);".to_vec());
        assert_eq!(output[4], b"(:0.1,:0.2,(:0.3,:0.4):0.5):0.0;".to_vec());
        assert_eq!(output[5], b"(A:0.1,B:0.2,(C:0.3,D:0.4):0.5);".to_vec());
        assert_eq!(output[6], b"(A:0.1,B:0.2,(C:0.3,D:0.4)E:0.5)F;".to_vec());
        assert_eq!(output[7], b"((B:0.2,(C:0.3,D:0.4)E:0.5)F:0.1)A;".to_vec());
    }

    #[test]
    fn test_splitting_edge_cases() {
        let path = format!(
            "{}/tests/data/edge_case_trees.nw",
            env!("CARGO_MANIFEST_DIR")
        );
        let output = get_output_vec(path);
        assert_eq!(output[0], b"[;]A;".to_vec());
        assert_eq!(output[1], b"[[A:21]]A;".to_vec());
        assert_eq!(output[2], b"[Test];".to_vec());
        assert_eq!(output[3], b";".to_vec());
        assert_eq!(output[4], b"();".to_vec());
        assert_eq!(output[5], b"(,);".to_vec());
        assert_eq!(output[6], b"((((((A))))));".to_vec());
        assert_eq!(output[7], b"(A)B;".to_vec());
        assert_eq!(output[8], b"(A,B);".to_vec());
        assert_eq!(output[9], b"(C,D);".to_vec());
        assert_eq!(output[10], b"(A[c1],B)[c2]:1[c3];".to_vec());
    }

    #[test]
    fn test_eof_error() {
        let path = format!("{}/tests/data/eof_error.nw", env!("CARGO_MANIFEST_DIR"));
        let file = File::open(path).unwrap();
        let tree_reader = TreeReader::new(BufReader::new(file));
        let res: Result<Vec<Vec<u8>>, Error> = tree_reader.collect();

        let err = res.expect_err("Expected to fail since the newick tree does not end");

        assert!(
            err.to_string()
                .contains("Unterminated or incomplete newick tree present in the file")
        );
    }
}
