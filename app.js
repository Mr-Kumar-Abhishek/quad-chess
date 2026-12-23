(() => {
  const PLAYER_NAMES = ['Red', 'Blue', 'Yellow', 'Green'];
  const GLYPHS = { 1: '♟', 2: '♞', 3: '♝', 4: '♜', 5: '♛', 6: '♚' };
  const PLAYER_FILL = ['#ef4444', '#3b82f6', '#facc15', '#22c55e'];
  const PLAYER_STROKE = ['#450a0a', '#172554', '#422006', '#052e16'];

  let wasm = null;
  let selectedCell = null;
  let legalTargets = new Set();
  let mySeat = null; // null = hotseat, 0..3 = locked PvP seat
  let boardRotation = 0; // 0, 90, 180, 270
  let peer = null;
  let conns = [];
  let hostConn = null;

  const boardSvg = document.getElementById('boardSvg');
  const turnBanner = document.getElementById('turnBanner');
  const turnLinkInput = document.getElementById('turnLink');
  const moveListEl = document.getElementById('moveList');

  function cellName(id) {
    const r = 14 - Math.floor(id / 14);
    const c = String.fromCharCode(97 + (id % 14));
    return `${c}${r}`;
  }

  function encodeMovesHex() {
    const n = wasm.qc_move_count();
    let hex = '';
    for (let i = 0; i < n; i++) {
      hex += wasm.qc_move_from(i).toString(16).padStart(2, '0');
      hex += wasm.qc_move_to(i).toString(16).padStart(2, '0');
    }
    return hex;
  }

  function applyMovesHex(hex) {
    wasm.qc_init();
    for (let i = 0; i + 3 < hex.length; i += 4) {
      const from = parseInt(hex.slice(i, i + 2), 16);
      const to = parseInt(hex.slice(i + 2, i + 4), 16);
      wasm.qc_make_move(from, to);
    }
  }

  function updateTurnLink() {
    const url = new URL(window.location.href);
    const hex = encodeMovesHex();
    if (hex) url.searchParams.set('moves', hex);
    else url.searchParams.delete('moves');
    url.searchParams.set('seat', String(wasm.qc_turn()));
    turnLinkInput.value = url.toString();
  }

  function render() {
    if (!wasm) return;
    const turn = wasm.qc_turn();
    const winner = wasm.qc_winner();
    const elim = wasm.qc_eliminated_mask();
    const check = wasm.qc_check_mask();
    const cls = ['red', 'blue', 'yellow', 'green'];

    for (let p = 0; p < 4; p++) {
      const el = document.getElementById(`badge${p}`);
      el.className = `badge ${cls[p]}`;
      el.classList.toggle('active', winner < 0 && turn === p);
      el.classList.toggle('eliminated', (elim & (1 << p)) !== 0);
      el.textContent =
        PLAYER_NAMES[p] +
        ((check & (1 << p)) !== 0 ? ' (CHK)' : '') +
        (mySeat === p ? ' ★' : '');
    }

    if (winner >= 0) {
      turnBanner.textContent = `🏆 ${PLAYER_NAMES[winner]} wins the 4-player match!`;
    } else {
      const seatHint = mySeat === null ? 'Hotseat' : `You: ${PLAYER_NAMES[mySeat]}`;
      turnBanner.textContent = `Turn: ${PLAYER_NAMES[turn]} · ${seatHint}`;
    }

    boardSvg.innerHTML = '';
    const g = document.createElementNS('http://www.w3.org/2000/svg', 'g');
    g.setAttribute('transform', `rotate(${boardRotation} 280 280)`);
    boardSvg.appendChild(g);

    const cellSize = 40;
    for (let r = 0; r < 14; r++) {
      for (let c = 0; c < 14; c++) {
        const id = r * 14 + c;
        if (wasm.qc_is_valid(id) === 0) continue;
        const x = c * cellSize;
        const y = r * cellSize;
        const cx = x + cellSize / 2;
        const cy = y + cellSize / 2;

        const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
        rect.setAttribute('x', String(x));
        rect.setAttribute('y', String(y));
        rect.setAttribute('width', String(cellSize));
        rect.setAttribute('height', String(cellSize));
        const isLight = (r + c) % 2 === 0;
        let fill = isLight ? '#d8c3a5' : '#6c584c';
        if (selectedCell === id) fill = '#f6bd60';
        else if (legalTargets.has(id)) fill = isLight ? '#90be6d' : '#43aa8b';
        rect.setAttribute('fill', fill);
        rect.setAttribute('stroke', '#1c1f24');
        rect.setAttribute('stroke-width', '1');
        rect.setAttribute('class', 'cell-rect');
        rect.addEventListener('click', () => onCellClick(id));
        g.appendChild(rect);

        const packed = wasm.qc_cell(id);
        if (packed !== 0) {
          const owner = packed >> 4;
          const kind = packed & 0xf;
          const txt = document.createElementNS('http://www.w3.org/2000/svg', 'text');
          txt.setAttribute('x', String(cx));
          txt.setAttribute('y', String(cy));
          if (boardRotation !== 0) {
            txt.setAttribute('transform', `rotate(${-boardRotation} ${cx} ${cy})`);
          }
          txt.setAttribute('class', 'piece-glyph');
          txt.setAttribute('fill', PLAYER_FILL[owner]);
          txt.setAttribute('stroke', PLAYER_STROKE[owner]);
          txt.setAttribute('stroke-width', '0.9');
          txt.textContent = GLYPHS[kind] || '?';
          g.appendChild(txt);
        } else if (legalTargets.has(id)) {
          const dot = document.createElementNS('http://www.w3.org/2000/svg', 'circle');
          dot.setAttribute('cx', String(cx));
          dot.setAttribute('cy', String(cy));
          dot.setAttribute('r', '5');
          dot.setAttribute('fill', 'rgba(14,17,23,0.55)');
          dot.style.pointerEvents = 'none';
          g.appendChild(dot);
        }
      }
    }

    const n = wasm.qc_move_count();
    moveListEl.innerHTML = '';
    for (let i = 0; i < n; i++) {
      const li = document.createElement('li');
      li.textContent = `${cellName(wasm.qc_move_from(i))} → ${cellName(wasm.qc_move_to(i))}`;
      moveListEl.appendChild(li);
    }
    updateTurnLink();
  }

  function broadcastState() {
    const payload = { type: 'sync', moves: encodeMovesHex() };
    if (hostConn && hostConn.open) hostConn.send(payload);
    for (const c of conns) {
      if (c.open) c.send(payload);
    }
  }

  function onCellClick(id) {
    if (!wasm || wasm.qc_winner() >= 0) return;
    const turn = wasm.qc_turn();
    if (mySeat !== null && mySeat !== turn) return;

    if (selectedCell !== null && legalTargets.has(id)) {
      if (wasm.qc_make_move(selectedCell, id) === 1) {
        selectedCell = null;
        legalTargets.clear();
        render();
        broadcastState();
        return;
      }
    }

    const packed = wasm.qc_cell(id);
    if (packed !== 0 && (packed >> 4) === turn) {
      selectedCell = id;
      legalTargets.clear();
      const count = wasm.qc_legal_moves_from(id);
      for (let i = 0; i < count; i++) {
        legalTargets.add(wasm.qc_legal_move_at(i));
      }
    } else {
      selectedCell = null;
      legalTargets.clear();
    }
    render();
  }

  function setupPvpRoom(code, seat) {
    mySeat = seat;
    boardRotation = (4 - seat) * 90 % 360;
    document.getElementById('pvpInfo').classList.remove('hidden');
    document.getElementById('roomCode').textContent = code;
    document.getElementById('seatLabel').textContent = `${PLAYER_NAMES[seat]} (Player ${seat + 1})`;

    const base = window.location.href.split('?')[0];
    document.getElementById('linkBlue').value = `${base}?room=${code}&seat=1`;
    document.getElementById('linkYellow').value = `${base}?room=${code}&seat=2`;
    document.getElementById('linkGreen').value = `${base}?room=${code}&seat=3`;

    const peerStatus = document.getElementById('peerStatus');
    if (typeof Peer === 'undefined') {
      peerStatus.textContent = 'Offline (use Async Turn Link)';
      return;
    }

    const peerId = seat === 0
      ? `quad-chess-${code}-host`
      : `quad-chess-${code}-p${seat}-${Math.random().toString(36).slice(2, 6)}`;
    peer = new Peer(peerId);
    peer.on('open', () => {
      if (seat === 0) {
        peerStatus.textContent = 'Host ready — share links!';
      } else {
        peerStatus.textContent = 'Connecting to host…';
        hostConn = peer.connect(`quad-chess-${code}-host`);
        hostConn.on('open', () => {
          peerStatus.textContent = 'Connected to PvP room';
          hostConn.send({ type: 'hello', seat });
        });
        hostConn.on('data', (msg) => {
          if (msg && msg.type === 'sync') {
            applyMovesHex(msg.moves || '');
            selectedCell = null;
            legalTargets.clear();
            render();
          }
        });
      }
    });
    peer.on('connection', (conn) => {
      conns.push(conn);
      peerStatus.textContent = `Connected (${conns.length} peer${conns.length > 1 ? 's' : ''})`;
      conn.on('open', () => conn.send({ type: 'sync', moves: encodeMovesHex() }));
      conn.on('data', (msg) => {
        if (msg && msg.type === 'sync') {
          applyMovesHex(msg.moves || '');
          for (const other of conns) {
            if (other !== conn && other.open) other.send(msg);
          }
          selectedCell = null;
          legalTargets.clear();
          render();
        }
      });
    });
    peer.on('error', () => {
      peerStatus.textContent = 'P2P unavailable — use Async Turn Link';
    });
  }

  async function boot() {
    const res = await fetch('./pkg/quad_chess_wasm.wasm');
    const bytes = await res.arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes, {});
    wasm = instance.exports;
    wasm.qc_init();

    const params = new URLSearchParams(window.location.search);
    if (params.get('moves')) {
      applyMovesHex(params.get('moves'));
    }
    if (params.get('room')) {
      const seat = Math.min(3, Math.max(0, parseInt(params.get('seat') || '1', 10) || 1));
      setupPvpRoom(params.get('room'), seat);
    } else if (params.get('seat') && params.get('moves')) {
      mySeat = Math.min(3, Math.max(0, parseInt(params.get('seat'), 10) || 0));
      boardRotation = (4 - mySeat) * 90 % 360;
    }
    render();
  }

  document.getElementById('btnCreateRoom').addEventListener('click', () => {
    const code = `QUAD-${Math.random().toString(36).slice(2, 6).toUpperCase()}`;
    const url = new URL(window.location.href);
    url.searchParams.set('room', code);
    url.searchParams.set('seat', '0');
    window.history.replaceState({}, '', url.toString());
    setupPvpRoom(code, 0);
    render();
  });

  document.getElementById('btnHotseat').addEventListener('click', () => {
    mySeat = null;
    document.getElementById('pvpInfo').classList.add('hidden');
    render();
  });

  document.getElementById('btnRotate')?.addEventListener('click', () => {
    boardRotation = (boardRotation + 90) % 360;
    render();
  });

  document.getElementById('btnNewGame').addEventListener('click', () => {
    if (!wasm) return;
    wasm.qc_init();
    selectedCell = null;
    legalTargets.clear();
    render();
    broadcastState();
  });

  document.querySelectorAll('[data-copy]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const input = document.getElementById(btn.dataset.copy);
      input.select();
      navigator.clipboard?.writeText(input.value);
      const old = btn.textContent;
      btn.textContent = 'Copied!';
      setTimeout(() => { btn.textContent = old; }, 1200);
    });
  });

  boot().catch((err) => {
    turnBanner.textContent = `WASM load error: ${err.message}`;
  });
})();
