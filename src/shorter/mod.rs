use std::path::{PathBuf, Path};

use dirs::home_dir;
use url::{Host, Url};

use crate::util::path::path_to_string;

#[cfg(test)] mod test;



pub fn shorten_url(url: &Url, max: usize) -> String {
    let host = match url.host() {
        Some(Host::Domain(domain)) => shorten_host(domain),
        _ => None,
    }.unwrap_or_else(|| o!(url.host_str().unwrap_or("")));
    let path = Path::new(url.path());

    let path_max = max.saturating_sub(host.len());
    let path = shorten_path(&path, path_max);

    if path.starts_with('/') {
        format!("{}{}", host, path)
    } else {
        format!("{}/{}", host, path)
    }
}

/// Returns the label just before the public suffix ("example" for "www.example.co.uk").
/// Private suffixes (e.g. "github.io") are not counted as suffixes.
pub fn shorten_host(host: &str) -> Option<String> {
    let host = host.trim_end_matches('.');
    let suffix = icann_suffix(host)?;
    let rest = host.strip_suffix(suffix)?.strip_suffix('.')?;
    rest.rsplit('.').next().filter(|it| !it.is_empty()).map(str::to_owned)
}

fn icann_suffix(host: &str) -> Option<&str> {
    let mut name = host;
    loop {
        let suffix = psl::suffix(name.as_bytes())?;
        let found = &name[name.len() - suffix.as_bytes().len()..];
        if suffix.typ() != Some(psl::Type::Private) {
            return Some(found);
        }
        name = found.split_once('.')?.1;
    }
}

pub fn shorten_path<T: AsRef<Path>>(path: &T, max: usize) -> String {
    let mut path = path.as_ref().to_path_buf();

    if let Some(home) = home_dir() {
        if path.starts_with(&home) {
            let mut s = path_to_string(&path);
            s.drain(0..path_to_string(&home).len());
            path = Path::new(&format!("~{}", s)).to_path_buf()
        }
    }

    while max < len(&path) {
        if let Some(short) = pop_front(&path) {
            path = short;
        } else {
            break;
        }
    }

    path_to_string(&path)
}


fn pop_front<T: AsRef<Path>>(path: &T) -> Option<PathBuf> {
    let mut cs = path.as_ref().components();
    let result = cs.next().map(|_| cs.as_path().to_path_buf());
    cs.next().and(result)
}


fn len<T: AsRef<Path>>(path: &T) -> usize {
    path.as_ref().to_str().map(str::len).unwrap_or(0)
}
