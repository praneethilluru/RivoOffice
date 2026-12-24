// RivoOffice GitHub Pages Interactive Showcase & Local Zero-Upload File Inspector
(() => {
  const $ = (s) => document.querySelector(s);
  const $$ = (s) => Array.from(document.querySelectorAll(s));

  // 1. Theme Switcher (Obsidian → Graphite → Swiss Light)
  const themes = ['obsidian', 'graphite', 'light'];
  const labels = { obsidian: 'Obsidian', graphite: 'Graphite', light: 'Light' };
  let themeIdx = 0;
  function applyTheme(name) {
    document.documentElement.setAttribute('data-theme', name);
    $('#theme-label').textContent = labels[name];
    themeIdx = Math.max(0, themes.indexOf(name));
  }
  $('#theme-toggle').addEventListener('click', () => {
    applyTheme(themes[(themeIdx + 1) % themes.length]);
  });

  // 2. Scroll Reveal & Animated Metric Counters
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
      const dur = 1200;
      const start = performance.now();
      const step = (now) => {
        const p = Math.min(1, (now - start) / dur);
        const eased = 1 - Math.pow(1 - p, 3);
        el.textContent = Math.round(target * eased) + suffix;
        if (p < 1) requestAnimationFrame(step);
      };
      requestAnimationFrame(step);
      countIo.unobserve(el);
    });
  }, { threshold: 0.4 });
  $$('.stat-num').forEach((el) => countIo.observe(el));

  // 3. 3D Mouse-Tilt Woven Prism & Spotlight Cards
  const stage = $('#prism-stage');
  const card = $('#prism-card');
  if (stage && card) {
    stage.addEventListener('pointermove', (e) => {
      const r = stage.getBoundingClientRect();
      const rx = ((e.clientY - r.top) / r.height - 0.5) * -18;
      const ry = ((e.clientX - r.left) / r.width - 0.5) * 18;
      card.style.animation = 'none';
      card.style.transform = `rotateX(${rx.toFixed(2)}deg) rotateY(${ry.toFixed(2)}deg)`;
    });
    stage.addEventListener('pointerleave', () => {
      card.style.transform = '';
      card.style.animation = '';
    });
  }

  $$('.spotlight').forEach((el) => {
    el.addEventListener('pointermove', (e) => {
      const r = el.getBoundingClientRect();
      el.style.setProperty('--mx', `${e.clientX - r.left}px`);
      el.style.setProperty('--my', `${e.clientY - r.top}px`);
    });
  });

  // 4. Subtle Ambient Particle Field
  const canvas = $('#particles');
  if (canvas && !window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
    const ctx = canvas.getContext('2d');
    let w = 0, h = 0;
    const pts = Array.from({ length: 34 }, () => ({
      x: Math.random(), y: Math.random(),
      vx: (Math.random() - 0.5) * 0.00028,
      vy: (Math.random() - 0.5) * 0.00028,
      r: Math.random() * 1.6 + 0.6,
    }));
    const resize = () => {
      w = canvas.width = window.innerWidth;
      h = canvas.height = window.innerHeight;
    };
    resize();
    window.addEventListener('resize', resize);
    const tick = () => {
      ctx.clearRect(0, 0, w, h);
      const isLight = document.documentElement.getAttribute('data-theme') === 'light';
      ctx.fillStyle = isLight ? 'rgba(5,150,105,0.28)' : 'rgba(52,211,153,0.38)';
      pts.forEach((p) => {
        p.x = (p.x + p.vx + 1) % 1;
        p.y = (p.y + p.vy + 1) % 1;
        ctx.beginPath();
        ctx.arc(p.x * w, p.y * h, p.r, 0, Math.PI * 2);
        ctx.fill();
      });
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  }

  // 5. Real Client-Side File Compatibility Inspector (Zero Upload!)
  const SAMPLES = {
    docx: {
      name: 'securities-report.docx',
      badge: ['SEND-SAFE', 'badge-ok'],
      rows: [
        ['True Format', 'Modern Word (.docx OOXML)'],
        ['Compatibility Mode', '15 (Office 2013–365 Clean)'],
        ['Font Portability', 'Calibri → Carlito (metric-exact)'],
        ['Macro Payload', 'None detected'],
        ['Path Safety', 'Verified (0 traversal entries)'],
      ],
    },
    xlsx: {
      name: 'coffee-sales-model.xlsx',
      badge: ['NORMALIZE', 'badge-warn'],
      rows: [
        ['True Format', 'Modern Excel (.xlsx OOXML)'],
        ['Formula Audit', '4 _xlfn.XLOOKUP prefixes ready to repair'],
        ['Worksheets / Charts', '22 sheets · 29 charts'],
        ['Macro Payload', 'None detected'],
        ['Recommended Action', 'Run Rivo Repair & Normalize'],
      ],
    },
    legacy: {
      name: 'legacy-contract-renamed.docx',
      badge: ['MISMATCH', 'badge-crit'],
      rows: [
        ['True Format', 'Legacy Word 97–2003 (OLE2 CFBF)'],
        ['Magic Bytes', 'D0 CF 11 E0 A1 B1 1A E1'],
        ['Extension Audit', 'Renamed legacy binary → .docx'],
        ['Macro Payload', 'Scan recommended before editing'],
        ['Recommended Action', 'Convert non-destructively to modern .docx'],
      ],
    },
    csv: {
      name: 'eu-metrics-export.csv',
      badge: ['ENCODING OK', 'badge-ok'],
      rows: [
        ['Encoding', 'UTF-8 (BOM detected)'],
        ['Delimiter / Decimal', 'Semicolon (;) · Decimal comma (,)'],
        ['Rows / Columns', '4,820 rows · 7 columns (12 duplicates)'],
        ['Inferred Types', 'Integer, Float, Date, Email, Text'],
        ['Recommended Action', 'Normalize to RFC-4180 UTF-8 & deduplicate'],
      ],
    },
  };

  function renderDiag(name, badgeText, badgeClass, rows) {
    $('#diag-name').textContent = name;
    const b = $('#diag-badge');
    b.textContent = badgeText;
    b.className = `badge ${badgeClass}`;
    $('#diag-rows').innerHTML = rows
      .map(([k, v]) => `<div class="diag-row"><span>${escapeHtml(k)}</span><span>${escapeHtml(v)}</span></div>`)
      .join('');
  }

  function escapeHtml(s) {
    return String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
  }

  renderDiag(SAMPLES.docx.name, SAMPLES.docx.badge[0], SAMPLES.docx.badge[1], SAMPLES.docx.rows);
  $$('.sample-btn').forEach((btn) => {
    btn.addEventListener('click', () => {
      $$('.sample-btn').forEach((b) => b.classList.remove('active'));
      btn.classList.add('active');
      const s = SAMPLES[btn.dataset.sample];
      if (s) renderDiag(s.name, s.badge[0], s.badge[1], s.rows);
    });
  });

  const OLE2 = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
  const containsAscii = (u8, str) => {
    const p = Array.from(str).map((c) => c.charCodeAt(0));
    outer: for (let i = 0; i <= u8.length - p.length; i++) {
      for (let j = 0; j < p.length; j++) if (u8[i + j] !== p[j]) continue outer;
      return true;
    }
    return false;
  };
  const containsUtf16 = (u8, str) => {
    const p = [];
    for (const ch of str) { p.push(ch.charCodeAt(0), 0); }
    outer: for (let i = 0; i <= u8.length - p.length; i++) {
      for (let j = 0; j < p.length; j++) if ((u8[i + j] | 0) !== p[j]) continue outer;
      return true;
    }
    return false;
  };

  async function inspectLocalFile(file) {
    const buf = new Uint8Array(await file.arrayBuffer());
    const ext = (file.name.split('.').pop() || '').toLowerCase();
    const isOle2 = OLE2.every((b, i) => buf[i] === b);
    const isZip = buf[0] === 0x50 && buf[1] === 0x4B && buf[2] === 0x03 && buf[3] === 0x04;
    const hasMacros = containsAscii(buf, 'vbaProject.bin');
    let fmt = 'Unknown / Binary';
    let badge = ['INSPECT', 'badge-warn'];
    let extra = [];

    if (isOle2) {
      if (containsUtf16(buf, 'EncryptedPackage') || containsUtf16(buf, 'EncryptionInfo')) {
        fmt = 'Encrypted Office Container (MS-OFFCRYPTO)';
        badge = ['ENCRYPTED', 'badge-warn'];
      } else if (containsUtf16(buf, 'WordDocument')) {
        fmt = 'Legacy Word 97–2003 (.doc OLE2)';
        badge = ext === 'docx' ? ['MISMATCH', 'badge-crit'] : ['LEGACY', 'badge-warn'];
      } else if (containsUtf16(buf, 'Workbook') || containsUtf16(buf, 'Book')) {
        fmt = 'Legacy Excel 97–2003 (.xls OLE2)';
        badge = ext === 'xlsx' ? ['MISMATCH', 'badge-crit'] : ['LEGACY', 'badge-warn'];
      } else if (containsUtf16(buf, 'PowerPoint Document')) {
        fmt = 'Legacy PowerPoint 97–2003 (.ppt OLE2)';
        badge = ext === 'pptx' ? ['MISMATCH', 'badge-crit'] : ['LEGACY', 'badge-warn'];
      } else {
        fmt = 'Legacy OLE2 / CFBF Container';
        badge = ['LEGACY', 'badge-warn'];
      }
      extra.push(['Magic Header', 'D0 CF 11 E0 A1 B1 1A E1']);
    } else if (isZip) {
      let headers = 0;
      for (let i = 0; i < buf.length - 4; i++) {
        if (buf[i] === 0x50 && buf[i+1] === 0x4B && buf[i+2] === 0x03 && buf[i+3] === 0x04) headers++;
      }
      fmt = containsAscii(buf, 'word/') ? 'Modern Word (.docx OOXML)'
          : containsAscii(buf, 'xl/') ? 'Modern Excel (.xlsx OOXML)'
          : containsAscii(buf, 'ppt/') ? 'Modern PowerPoint (.pptx OOXML)'
          : containsAscii(buf, 'oasis.opendocument') ? 'OpenDocument Archive (.odt/.ods/.odp)'
          : 'ZIP-based Document Archive';
      badge = hasMacros ? ['MACROS', 'badge-warn'] : ['SEND-SAFE', 'badge-ok'];
      extra.push(['ZIP Local Headers', String(headers)]);
    } else if (ext === 'csv' || ext === 'tsv') {
      const txt = new TextDecoder('utf-8', { fatal: false }).decode(buf.slice(0, 65536));
      const lines = txt.split(/\r?\n/).filter((l) => l.trim().length > 0);
      const semi = (lines[0] || '').split(';').length;
      const comma = (lines[0] || '').split(',').length;
      const tab = (lines[0] || '').split('\t').length;
      const delim = tab >= semi && tab >= comma && tab > 1 ? 'TAB (\\t)' : semi > comma ? 'Semicolon (;)' : 'Comma (,)';
      const cols = Math.max(semi, comma, tab);
      const bom = buf[0] === 0xEF && buf[1] === 0xBB && buf[2] === 0xBF ? 'UTF-8 (BOM)' : 'UTF-8';
      fmt = 'Delimited Text (.csv/.tsv)';
      badge = ['PROFILED', 'badge-ok'];
      extra.push(['Encoding', bom], ['Delimiter', delim], ['Preview Rows / Cols', `${Math.max(0, lines.length - 1)} rows · ${cols} cols`]);
    } else if (buf[0] === 0x25 && buf[1] === 0x50 && buf[2] === 0x44 && buf[3] === 0x46) {
      fmt = 'PDF Document (.pdf)';
      badge = ['SEND-SAFE', 'badge-ok'];
    } else if (containsAscii(buf.slice(0, 32), '{\\rtf')) {
      fmt = 'Rich Text Format (.rtf)';
      badge = ['LEGACY RTF', 'badge-warn'];
    }

    const rows = [
      ['True Format', fmt],
      ['File Size', `${(file.size / 1024).toFixed(1)} KB`],
      ['Macro Payload', hasMacros ? 'VBA macro detected (vbaProject.bin)' : 'None detected'],
      ...extra,
      ['Privacy', 'Analyzed locally · 0 bytes uploaded'],
    ];
    renderDiag(file.name, badge[0], badge[1], rows);
  }

  const dz = $('#dropzone');
  const fi = $('#file-input');
  if (dz && fi) {
    dz.addEventListener('dragover', (e) => { e.preventDefault(); dz.classList.add('dragover'); });
    dz.addEventListener('dragleave', () => dz.classList.remove('dragover'));
    dz.addEventListener('drop', (e) => {
      e.preventDefault(); dz.classList.remove('dragover');
      if (e.dataTransfer.files[0]) inspectLocalFile(e.dataTransfer.files[0]);
    });
    fi.addEventListener('change', () => {
      if (fi.files[0]) inspectLocalFile(fi.files[0]);
    });
  }

  // 6. Copy MCP JSON Button
  $('#copy-mcp').addEventListener('click', async () => {
    await navigator.clipboard.writeText($('#mcp-code').textContent);
    const btn = $('#copy-mcp');
    btn.textContent = 'Copied!';
    setTimeout(() => (btn.textContent = 'Copy JSON'), 1600);
  });

  // 7. Live Command Palette (Ctrl+K / Cmd+K)
  const commands = [
    { label: 'Jump to Browser Inspector', hint: 'Playground', run: () => location.hash = '#inspector' },
    { label: 'Jump to Capabilities', hint: 'Features', run: () => location.hash = '#features' },
    { label: 'Jump to MCP Server', hint: 'AI Tools', run: () => location.hash = '#mcp' },
    { label: 'Jump to Downloads', hint: 'Releases', run: () => location.hash = '#downloads' },
    { label: 'Theme: Obsidian Charcoal', hint: 'Dark', run: () => applyTheme('obsidian') },
    { label: 'Theme: Graphite Studio', hint: 'Matte', run: () => applyTheme('graphite') },
    { label: 'Theme: Swiss Light', hint: 'Light', run: () => applyTheme('light') },
    { label: 'Load Sample: Renamed Legacy (.docx)', hint: 'Inspector', run: () => { location.hash = '#inspector'; renderDiag(SAMPLES.legacy.name, SAMPLES.legacy.badge[0], SAMPLES.legacy.badge[1], SAMPLES.legacy.rows); } },
    { label: 'Load Sample: EU Metrics (.csv)', hint: 'Inspector', run: () => { location.hash = '#inspector'; renderDiag(SAMPLES.csv.name, SAMPLES.csv.badge[0], SAMPLES.csv.badge[1], SAMPLES.csv.rows); } },
    { label: 'Open GitHub Repository', hint: 'External', run: () => window.open('https://github.com/praneethilluru/RivoOffice', '_blank') },
    { label: 'Open Latest Releases', hint: 'External', run: () => window.open('https://github.com/praneethilluru/RivoOffice/releases', '_blank') },
  ];

  const backdrop = $('#palette-backdrop');
  const pInput = $('#palette-input');
  const pList = $('#palette-list');
  let activeIdx = 0;

  function renderPalette(q = '') {
    const query = q.trim().toLowerCase();
    const filtered = commands.filter((c) => c.label.toLowerCase().includes(query) || c.hint.toLowerCase().includes(query));
    activeIdx = 0;
    pList.innerHTML = filtered.map((c, i) => `<li class="${i === 0 ? 'active' : ''}" data-i="${i}"><span>${escapeHtml(c.label)}</span><small>${escapeHtml(c.hint)}</small></li>`).join('');
    Array.from(pList.children).forEach((li, i) => {
      li.addEventListener('click', () => { filtered[i].run(); closePalette(); });
    });
    return filtered;
  }
  function openPalette() {
    backdrop.hidden = false;
    pInput.value = '';
    renderPalette('');
    setTimeout(() => pInput.focus(), 10);
  }
  function closePalette() { backdrop.hidden = true; }

  $('#open-palette').addEventListener('click', openPalette);
  backdrop.addEventListener('click', (e) => { if (e.target === backdrop) closePalette(); });
  pInput.addEventListener('input', () => renderPalette(pInput.value));
  window.addEventListener('keydown', (e) => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      backdrop.hidden ? openPalette() : closePalette();
    } else if (e.key === 'Escape' && !backdrop.hidden) {
      closePalette();
    } else if (!backdrop.hidden && (e.key === 'ArrowDown' || e.key === 'ArrowUp' || e.key === 'Enter')) {
      const items = Array.from(pList.children);
      if (!items.length) return;
      if (e.key === 'ArrowDown') { e.preventDefault(); activeIdx = (activeIdx + 1) % items.length; }
      else if (e.key === 'ArrowUp') { e.preventDefault(); activeIdx = (activeIdx - 1 + items.length) % items.length; }
      else if (e.key === 'Enter') { e.preventDefault(); items[activeIdx].click(); return; }
      items.forEach((li, i) => li.classList.toggle('active', i === activeIdx));
    }
  });
})();
