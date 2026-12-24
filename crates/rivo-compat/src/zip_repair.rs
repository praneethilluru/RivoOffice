// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! Damaged/corrupted OOXML archive & XML auto-repair with ZIP-bomb defense,
//! path-traversal blocking, tag balancing, and soft-lock unlocking.

use crate::atomic_io::is_safe_archive_entry;

#[derive(Clone, Debug)]
pub struct ZipRepairLimits {
    /// Maximum allowed single decompressed entry size (bytes). Default: 256 MiB.
    pub max_entry_bytes: u64,
    /// Maximum allowed total extracted bytes. Default: 1 GiB.
    pub max_total_bytes: u64,
    /// Maximum allowed compression ratio (uncompressed / compressed). Default: 100×.
    pub max_compression_ratio: u64,
    /// Maximum allowed number of entries in an archive. Default: 20,000.
    pub max_entries: usize,
}

impl Default for ZipRepairLimits {
    fn default() -> Self {
        Self {
            max_entry_bytes: 256 * 1024 * 1024,
            max_total_bytes: 1024 * 1024 * 1024,
            max_compression_ratio: 100,
            max_entries: 20_000,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ZipRepairReport {
    pub local_headers_found: usize,
    pub blocked_unsafe_paths: Vec<String>,
    pub zip_bomb_warnings: Vec<String>,
    pub xml_control_chars_stripped: usize,
    pub xml_tags_closed: Vec<String>,
    pub soft_locks_removed: usize,
    pub orphaned_rels_pruned: usize,
    pub content_types_repaired: bool,
}

/// Scans a possibly truncated/corrupted ZIP byte slice using local file headers
/// (`PK\x03\x04`) and validates every entry against ZIP-bomb and path-traversal limits.
pub fn repair_zip_archive(data: &[u8], limits: &ZipRepairLimits) -> ZipRepairReport {
    let mut report = ZipRepairReport::default();
    let mut total_uncompressed: u64 = 0;
    let mut i = 0usize;

    while i + 30 <= data.len() {
        if &data[i..i + 4] == b"PK\x03\x04" {
            let comp_size = u32::from_le_bytes([data[i + 18], data[i + 19], data[i + 20], data[i + 21]]) as u64;
            let uncomp_size = u32::from_le_bytes([data[i + 22], data[i + 23], data[i + 24], data[i + 25]]) as u64;
            let name_len = u16::from_le_bytes([data[i + 26], data[i + 27]]) as usize;
            let extra_len = u16::from_le_bytes([data[i + 28], data[i + 29]]) as usize;

            let name_start = i + 30;
            let name_end = name_start.saturating_add(name_len);
            if name_end > data.len() {
                break;
            }
            let entry_name = String::from_utf8_lossy(&data[name_start..name_end]).to_string();

            if report.local_headers_found >= limits.max_entries {
                report
                    .zip_bomb_warnings
                    .push(format!("Entry count exceeded limit ({})", limits.max_entries));
                break;
            }
            report.local_headers_found += 1;

            if !is_safe_archive_entry(&entry_name) {
                report.blocked_unsafe_paths.push(entry_name.clone());
            }
            if uncomp_size > limits.max_entry_bytes {
                report.zip_bomb_warnings.push(format!(
                    "Entry exceeds max size limit ({uncomp_size} > {})",
                    limits.max_entry_bytes
                ));
            }
            if comp_size > 0 && uncomp_size / comp_size > limits.max_compression_ratio {
                report.zip_bomb_warnings.push(format!(
                    "Suspicious compression ratio ({}x > {}x) on {entry_name}",
                    uncomp_size / comp_size,
                    limits.max_compression_ratio
                ));
            }
            total_uncompressed = total_uncompressed.saturating_add(uncomp_size);
            if total_uncompressed > limits.max_total_bytes {
                report.zip_bomb_warnings.push(format!(
                    "Total extracted size exceeds limit ({total_uncompressed} > {})",
                    limits.max_total_bytes
                ));
                break;
            }

            let next = name_end.saturating_add(extra_len).saturating_add(comp_size as usize);
            i = if next > i { next } else { i + 4 };
        } else {
            i += 1;
        }
    }
    report
}

/// Strips illegal XML 1.0 control characters and balances any unclosed tags in a
/// truncated or malformed OOXML fragment.
pub fn repair_xml_fragment(input: &str) -> (String, usize, Vec<String>) {
    let mut stripped = 0usize;
    let mut clean = String::with_capacity(input.len());
    for ch in input.chars() {
        let code = ch as u32;
        let legal = code == 0x09 || code == 0x0A || code == 0x0D || code >= 0x20;
        if legal {
            clean.push(ch);
        } else {
            stripped += 1;
        }
    }

    // Track open element stack using lightweight byte-safe scan.
    let mut stack: Vec<String> = Vec::new();
    let bytes = clean.as_bytes();
    let mut idx = 0usize;
    while idx < bytes.len() {
        if bytes[idx] == b'<' {
            let start = idx + 1;
            if start >= bytes.len() {
                break;
            }
            // Skip XML declarations, comments, CDATA
            if bytes[start] == b'?' || bytes[start] == b'!' {
                if let Some(gt) = clean[start..].find('>') {
                    idx = start + gt + 1;
                    continue;
                }
                break;
            }
            let is_close = bytes[start] == b'/';
            let name_start = if is_close { start + 1 } else { start };
            let Some(gt_rel) = clean[name_start..].find('>') else {
                break;
            };
            let inner = &clean[name_start..name_start + gt_rel];
            let self_closing = !is_close && inner.trim_end().ends_with('/');
            let tag_name: String = inner
                .chars()
                .take_while(|c| !c.is_whitespace() && *c != '/' && *c != '>')
                .collect();
            if !tag_name.is_empty() && !self_closing {
                if is_close {
                    if let Some(pos) = stack.iter().rposition(|t| t == &tag_name) {
                        stack.truncate(pos);
                    }
                } else {
                    stack.push(tag_name);
                }
            }
            idx = name_start + gt_rel + 1;
        } else {
            idx += 1;
        }
    }

    let mut closed = Vec::new();
    while let Some(tag) = stack.pop() {
        clean.push_str("</");
        clean.push_str(&tag);
        clean.push('>');
        closed.push(tag);
    }

    (clean, stripped, closed)
}

/// Ensures `[Content_Types].xml` has valid XML header and root `<Types>` element.
pub fn sanitize_content_types(xml: &str) -> (String, bool) {
    let trimmed = xml.trim();
    if trimmed.is_empty() || !trimmed.contains("<Types") {
        let fallback = concat!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>",
            "<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">",
            "<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>",
            "<Default Extension=\"xml\" ContentType=\"application/xml\"/>",
            "</Types>"
        );
        return (fallback.to_string(), true);
    }
    let (repaired, stripped, closed) = repair_xml_fragment(trimmed);
    (repaired, stripped > 0 || !closed.is_empty())
}

/// Removes stale soft read-only / edit-lock XML elements when user confirms unlock.
pub fn unlock_soft_locks(xml: &str) -> (String, usize) {
    let mut out = xml.to_string();
    let mut removed = 0usize;
    for tag_name in [
        "w:documentProtection",
        "w:writeProtection",
        "sheetProtection",
        "workbookProtection",
        "readOnlyRecommended",
    ] {
        loop {
            let needle = format!("<{tag_name}");
            let Some(start) = out.find(&needle) else {
                break;
            };
            let rest = &out[start..];
            if let Some(end_self) = rest.find("/>") {
                // Make sure this self-close belongs to the same tag before any '>'
                let first_gt = rest.find('>').unwrap_or(end_self + 1);
                if end_self + 1 == first_gt {
                    out.replace_range(start..start + end_self + 2, "");
                    removed += 1;
                    continue;
                }
            }
            let close_tag = format!("</{tag_name}>");
            if let Some(close_rel) = rest.find(&close_tag) {
                out.replace_range(start..start + close_rel + close_tag.len(), "");
                removed += 1;
                continue;
            }
            break;
        }
    }
    (out, removed)
}

/// Prunes orphaned `<Relationship ... Target="..."/>` entries whose targets are missing
/// from the supplied set of existing archive paths.
pub fn prune_orphaned_rels(rels_xml: &str, existing_paths: &[String]) -> (String, usize) {
    let mut pruned = 0usize;
    let mut out = String::with_capacity(rels_xml.len());
    let mut cursor = 0usize;

    while let Some(rel_start) = rels_xml[cursor..].find("<Relationship") {
        let abs_start = cursor + rel_start;
        out.push_str(&rels_xml[cursor..abs_start]);
        let rest = &rels_xml[abs_start..];
        let Some(end_rel) = rest.find("/>") else {
            out.push_str(rest);
            return (out, pruned);
        };
        let tag = &rest[..end_rel + 2];
        let is_external = tag.contains("TargetMode=\"External\"");
        let keep = if is_external {
            true
        } else if let Some(t_idx) = tag.find("Target=\"") {
            let t_rest = &tag[t_idx + 8..];
            if let Some(q_end) = t_rest.find('"') {
                let target = t_rest[..q_end].trim_start_matches('/');
                existing_paths
                    .iter()
                    .any(|p| p.trim_start_matches('/').eq_ignore_ascii_case(target) || p.ends_with(target))
            } else {
                true
            }
        } else {
            true
        };
        if keep {
            out.push_str(tag);
        } else {
            pruned += 1;
        }
        cursor = abs_start + end_rel + 2;
    }
    out.push_str(&rels_xml[cursor..]);
    (out, pruned)
}
