// RivoOffice — Minimalist interactions & 100%-local browser file inspector
(() => {
  const $ = (s) => document.querySelector(s);
  const $$ = (s) => Array.from(document.querySelectorAll(s));

  // Calm scroll reveal
  const io = new IntersectionObserver((entries) => {
    entries.forEach((e) => {
      if (e.isIntersecting) {
        e.target.classList.add('in');
        io.unobserve(e.target);
      }
    });
  }, { threshold: 0.12 });
  $$('.fade-up').forEach((el) => io.observe(el));

  // Subtle hero mark scroll scale
  const mark = $('#hero-mark');
  if (mark && !window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
    window.addEventListener('scroll', () => {
      const y = Math.min(window.scrollY, 600);
      const scale = 1 - y * 0.00025;
      mark.style.transform = `translateY(${y * 0.08}px) scale(${scale.toFixed(4)})`;
    }, { passive: true });
  }

  // Copy MCP config
  const copyBtn = $('#copy-mcp');
  if (copyBtn) {
    copyBtn.addEventListener('click', async () => {
      await navigator.clipboard.writeText('{ "mcpServers": { "rivooffice": { "command": "rivooffice", "args": ["--mcp"] } } }');
      copyBtn.textContent = 'Copied';
      setTimeout(() => (copyBtn.textContent = 'Copy'), 1500);
    });
  }

  // Local compatibility inspector (zero upload)
  const SAMPLES = {
    docx: {
      name: 'securities-report.docx',
      status: ['Send-Safe', 'ok'],
      rows: [
        ['True Format', 'Modern Word (.docx OOXML)'],
        ['Compatibility Mode', '15 (Office 2013–365)'],
        ['Font Mapping', 'Calibri → Carlito'],
        ['Macros', 'None'],
        ['Path Safety', 'Verified'],
      ],
    },
    xlsx: {
      name: 'coffee-sales-model.xlsx',
      status: ['Normalize', 'warn'],
      rows: [
        ['True Format', 'Modern Excel (.xlsx OOXML)'],
        ['Formula Audit', '4 _xlfn. prefixes found'],
        ['Structure', '22 sheets · 29 charts'],
        ['Macros', 'None'],
        ['Action', 'Rivo Repair & Normalize'],
      ],
    },
    legacy: {
      name: 'legacy-contract-renamed.docx',
      status: ['Mismatch', 'crit'],
      rows: [
        ['True Format', 'Legacy Word 97–2003 (OLE2)'],
        ['Magic Header', 'D0 CF 11 E0 A1 B1 1A E1'],
        ['Extension', 'Renamed binary → .docx'],
        ['Action', 'Convert to modern .docx'],
      ],
    },
    csv: {
      name: 'eu-metrics-export.csv',
      status: ['Profiled', 'ok'],
      rows: [
        ['Encoding', 'UTF-8 (BOM)'],
        ['Delimiter', 'Semicolon (;) · Decimal comma'],
        ['Dimensions', '4,820 rows · 7 columns'],
        ['Duplicates', '12 removable'],
      ],
    },
  };

  const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

  function render(name, [label, cls], rows) {
    $('#diag-name').textContent = name;
    const b = $('#diag-badge');
    b.textContent = label;
    b.className = `status ${cls}`;
    $('#diag-rows').innerHTML = rows
      .map(([k, v]) => `<div class="result-row"><dt>${esc(k)}</dt><dd>${esc(v)}</dd></div>`)
      .join('');
  }

  render(SAMPLES.docx.name, SAMPLES.docx.status, SAMPLES.docx.rows);
  $$('.seg-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      $$('.seg-btn').forEach((b) => b.classList.remove('active'));
      btn.classList.add('active');
      const s = SAMPLES[btn.dataset.sample];
      if (s) render(s.name, s.status, s.rows);
    });
  });

  const OLE2 = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
  const hasAscii = (u8, str) => {
    const p = Array.from(str).map((c) => c.charCodeAt(0));
    outer: for (let i = 0; i <= u8.length - p.length; i++) {
      for (let j = 0; j < p.length; j++) if (u8[i + j] !== p[j]) continue outer;
      return true;
    }
    return false;
  };
  const hasUtf16 = (u8, str) => {
    const p = [];
    for (const ch of str) p.push(ch.charCodeAt(0), 0);
    outer: for (let i = 0; i <= u8.length - p.length; i++) {
      for (let j = 0; j < p.length; j++) if (u8[i + j] !== p[j]) continue outer;
      return true;
    }
    return false;
  };

  async function inspect(file) {
    const buf = new Uint8Array(await file.arrayBuffer());
    const ext = (file.name.split('.').pop() || '').toLowerCase();
    const isOle2 = OLE2.every((b, i) => buf[i] === b);
    const isZip = buf[0] === 0x50 && buf[1] === 0x4B && buf[2] === 0x03 && buf[3] === 0x04;
    const macros = hasAscii(buf, 'vbaProject.bin');
    let fmt = 'Unknown Format';
    let status = ['Inspect', 'warn'];
    const extra = [];

    if (isOle2) {
      if (hasUtf16(buf, 'EncryptedPackage') || hasUtf16(buf, 'EncryptionInfo')) {
        fmt = 'Encrypted Office Container';
      } else if (hasUtf16(buf, 'WordDocument')) {
        fmt = 'Legacy Word 97–2003 (.doc)';
        if (ext === 'docx') status = ['Mismatch', 'crit'];
      } else if (hasUtf16(buf, 'Workbook') || hasUtf16(buf, 'Book')) {
        fmt = 'Legacy Excel 97–2003 (.xls)';
        if (ext === 'xlsx') status = ['Mismatch', 'crit'];
      } else if (hasUtf16(buf, 'PowerPoint Document')) {
        fmt = 'Legacy PowerPoint 97–2003 (.ppt)';
        if (ext === 'pptx') status = ['Mismatch', 'crit'];
      } else {
        fmt = 'Legacy OLE2 Container';
      }
      extra.push(['Magic Header', 'D0 CF 11 E0 A1 B1 1A E1']);
    } else if (isZip) {
      let count = 0;
      for (let i = 0; i < buf.length - 4; i++) {
        if (buf[i] === 0x50 && buf[i + 1] === 0x4B && buf[i + 2] === 0x03 && buf[i + 3] === 0x04) count++;
      }
      fmt = hasAscii(buf, 'word/') ? 'Modern Word (.docx)'
          : hasAscii(buf, 'xl/') ? 'Modern Excel (.xlsx)'
          : hasAscii(buf, 'ppt/') ? 'Modern PowerPoint (.pptx)'
          : hasAscii(buf, 'oasis.opendocument') ? 'OpenDocument Archive'
          : 'ZIP Archive';
      status = macros ? ['Macros', 'warn'] : ['Send-Safe', 'ok'];
      extra.push(['ZIP Entries', String(count)]);
    } else if (ext === 'csv' || ext === 'tsv') {
      const txt = new TextDecoder('utf-8', { fatal: false }).decode(buf.slice(0, 65536));
      const lines = txt.split(/\r?\n/).filter((l) => l.trim());
      const first = lines[0] || '';
      const semi = first.split(';').length;
      const comma = first.split(',').length;
      const tab = first.split('\t').length;
      const delim = tab >= semi && tab >= comma && tab > 1 ? 'Tab' : semi > comma ? 'Semicolon (;)' : 'Comma (,)';
      fmt = 'Delimited Text (.csv/.tsv)';
      status = ['Profiled', 'ok'];
      extra.push(['Delimiter', delim], ['Rows / Columns', `${Math.max(0, lines.length - 1)} · ${Math.max(semi, comma, tab)}`]);
    } else if (buf[0] === 0x25 && buf[1] === 0x50 && buf[2] === 0x44 && buf[3] === 0x46) {
      fmt = 'PDF Document (.pdf)';
      status = ['Send-Safe', 'ok'];
    } else if (hasAscii(buf.slice(0, 32), '{\\rtf')) {
      fmt = 'Rich Text Format (.rtf)';
      status = ['Legacy RTF', 'warn'];
    }

    render(file.name, status, [
      ['True Format', fmt],
      ['File Size', `${(file.size / 1024).toFixed(1)} KB`],
      ['Macros', macros ? 'Detected (vbaProject.bin)' : 'None'],
      ...extra,
      ['Privacy', '0 bytes uploaded'],
    ]);
  }

  const dz = $('#dropzone');
  const fi = $('#file-input');
  if (dz && fi) {
    dz.addEventListener('dragover', (e) => { e.preventDefault(); dz.classList.add('dragover'); });
    dz.addEventListener('dragleave', () => dz.classList.remove('dragover'));
    dz.addEventListener('drop', (e) => {
      e.preventDefault(); dz.classList.remove('dragover');
      if (e.dataTransfer.files[0]) inspect(e.dataTransfer.files[0]);
    });
    fi.addEventListener('change', () => {
      if (fi.files[0]) inspect(fi.files[0]);
    });
  }
})();
