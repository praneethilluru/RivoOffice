// RivoOffice — Apple Keynote-grade smooth interactions & 100%-local browser inspector
(() => {
  const $ = (s) => document.querySelector(s);
  const $$ = (s) => Array.from(document.querySelectorAll(s));
  const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  // 1. Scroll Progress Hairline & Frosted Nav Shadow
  const nav = $('#global-nav');
  const prog = $('#scroll-progress');
  const markTilt = $('#mark-tilt');
  const onScroll = () => {
    const sy = window.scrollY;
    const max = Math.max(1, document.documentElement.scrollHeight - window.innerHeight);
    if (prog) prog.style.width = `${Math.min(100, (sy / max) * 100).toFixed(2)}%`;
    if (nav) nav.classList.toggle('scrolled', sy > 12);
    if (markTilt && !reduced) {
      const clamped = Math.min(sy, 650);
      markTilt.style.translate = `0 ${Math.round(clamped * 0.09)}px`;
    }
  };
  window.addEventListener('scroll', onScroll, { passive: true });
  onScroll();

  // 1b. Sliding Hover Pill inside the Floating Navigation Bar
  const navLinks = $('#nav-links');
  const navPill = $('#nav-hover-pill');
  if (navLinks && navPill) {
    const anchors = Array.from(navLinks.querySelectorAll('a'));
    anchors.forEach((a) => {
      a.addEventListener('pointerenter', () => {
        navPill.style.width = `${a.offsetWidth}px`;
        navPill.style.transform = `translateX(${a.offsetLeft}px)`;
        navPill.style.opacity = '1';
      });
    });
    navLinks.addEventListener('pointerleave', () => {
      navPill.style.opacity = '0';
    });
  }

  // 2. Smooth 3D Mouse Tilt on Hero Emblem
  const stage = $('#hero-stage');
  if (stage && markTilt && !reduced) {
    stage.addEventListener('pointermove', (e) => {
      const r = stage.getBoundingClientRect();
      const rx = ((e.clientY - r.top) / r.height - 0.5) * -16;
      const ry = ((e.clientX - r.left) / r.width - 0.5) * 16;
      markTilt.style.animation = 'none';
      markTilt.style.transform = `rotateX(${rx.toFixed(2)}deg) rotateY(${ry.toFixed(2)}deg)`;
    });
    stage.addEventListener('pointerleave', () => {
      markTilt.style.transform = '';
      markTilt.style.animation = '';
    });
  }

  // 3. Staggered Scroll Reveals & Animated Counters
  const io = new IntersectionObserver((entries) => {
    entries.forEach((e) => {
      if (e.isIntersecting) {
        e.target.classList.add('in');
        io.unobserve(e.target);
      }
    });
  }, { threshold: 0.14 });
  $$('.reveal').forEach((el) => io.observe(el));

  const countIo = new IntersectionObserver((entries) => {
    entries.forEach((e) => {
      if (!e.isIntersecting) return;
      const el = e.target;
      const target = Number(el.dataset.target || 0);
      const suffix = el.dataset.suffix || '';
      const dur = 1150;
      const start = performance.now();
      const tick = (now) => {
        const p = Math.min(1, (now - start) / dur);
        const eased = 1 - Math.pow(1 - p, 4);
        el.textContent = Math.round(target * eased) + suffix;
        if (p < 1) requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
      countIo.unobserve(el);
    });
  }, { threshold: 0.4 });
  $$('.counter').forEach((el) => countIo.observe(el));

  // 4. Sliding macOS/iOS-style Segmented Control Thumb Helper
  function initSegmented(trackId, onSelect) {
    const track = document.getElementById(trackId);
    if (!track) return;
    const thumb = track.querySelector('.seg-thumb');
    const btns = Array.from(track.querySelectorAll('.seg-btn'));
    const place = (btn) => {
      if (!thumb || !btn) return;
      thumb.style.width = `${btn.offsetWidth}px`;
      thumb.style.transform = `translateX(${btn.offsetLeft - 4}px)`;
    };
    requestAnimationFrame(() => place(track.querySelector('.seg-btn.active') || btns[0]));
    window.addEventListener('resize', () => place(track.querySelector('.seg-btn.active')));
    btns.forEach((btn) => {
      btn.addEventListener('click', () => {
        btns.forEach((b) => b.classList.remove('active'));
        btn.classList.add('active');
        place(btn);
        onSelect(btn);
      });
    });
  }

  // Interactive Before/After Compatibility Showcase
  const COMPAT = {
    mode: {
      bTitle: 'compatibilityMode = 12',
      bDesc: 'Deprecated Word 2003/2007 namespaces, legacy line-spacing quirks, and shifted tables.',
      aTitle: 'ECMA-376 Mode 15+',
      aDesc: 'Upgraded namespaces, clean modern layout, original file preserved untouched.',
    },
    ole2: {
      bTitle: 'contract.docx (OLE2 Binary)',
      bDesc: 'A legacy Word 97–2003 binary renamed to .docx — fails to open in standard editors.',
      aTitle: 'Detected & Extracted',
      aDesc: 'Magic-byte inspection catches the mismatch and routes cleanly for non-destructive conversion.',
    },
    xml: {
      bTitle: 'Truncated XML & Bad .rels',
      bDesc: 'Illegal control chars, unclosed tags, orphaned targets, or stale read-only soft locks.',
      aTitle: 'Repaired & Unlocked',
      aDesc: 'Stack-balanced XML, sanitized [Content_Types].xml, pruned relationships, ZIP-bomb safe.',
    },
    csv: {
      bTitle: 'Shift-JIS / Semicolon CSV',
      bDesc: 'Garbled characters and broken numeric columns from European decimal commas (4,50).',
      aTitle: 'Normalized UTF-8 CSV',
      aDesc: 'Auto-detected encoding, unified delimiters, dot decimals, and instant duplicate removal.',
    },
  };

  initSegmented('compat-tabs', (btn) => {
    const data = COMPAT[btn.dataset.compat];
    const grid = $('#compare-grid');
    if (!data || !grid) return;
    grid.classList.add('swap');
    setTimeout(() => {
      $('#cmp-before-title').textContent = data.bTitle;
      $('#cmp-before-desc').textContent = data.bDesc;
      $('#cmp-after-title').textContent = data.aTitle;
      $('#cmp-after-desc').textContent = data.aDesc;
      grid.classList.remove('swap');
    }, 180);
  });

  // 5. Copy MCP JSON
  const copyBtn = $('#copy-mcp');
  if (copyBtn) {
    copyBtn.addEventListener('click', async () => {
      await navigator.clipboard.writeText('{ "mcpServers": { "rivooffice": { "command": "rivooffice", "args": ["--mcp"] } } }');
      copyBtn.textContent = 'Copied ✓';
      setTimeout(() => (copyBtn.textContent = 'Copy'), 1500);
    });
  }

  // 6. Local Zero-Upload Browser File Inspector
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
      .map(([k, v], i) => `<div class="result-row" style="animation-delay:${i * 45}ms"><dt>${esc(k)}</dt><dd>${esc(v)}</dd></div>`)
      .join('');
  }

  render(SAMPLES.docx.name, SAMPLES.docx.status, SAMPLES.docx.rows);
  initSegmented('inspector-tabs', (btn) => {
    const s = SAMPLES[btn.dataset.sample];
    if (s) render(s.name, s.status, s.rows);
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
