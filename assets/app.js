(() => {
  const prefersReducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)');

  // 1. Dynamic celebratory days counter from ISO birth date
  const ageCounter = document.getElementById('age-counter');
  if (ageCounter && ageCounter.dataset.birthDate) {
    const parts = ageCounter.dataset.birthDate.split('-').map(Number);
    if (parts.length === 3 && parts.every((n) => Number.isFinite(n))) {
      const birthUtc = Date.UTC(parts[0], parts[1] - 1, parts[2]);
      const now = new Date();
      const todayUtc = Date.UTC(now.getUTCFullYear(), now.getUTCMonth(), now.getUTCDate());
      const days = Math.floor((todayUtc - birthUtc) / 86_400_000);
      if (days >= 0) {
        ageCounter.textContent = `${ageCounter.textContent} · ${days} days bright`;
      }
    }
  }

  // 2. Gallery category filters
  const galleryButtons = Array.from(document.querySelectorAll('[data-gallery-filter]'));
  const gallerySlots = Array.from(document.querySelectorAll('#gallery-list .pinned-slot'));
  for (const btn of galleryButtons) {
    btn.addEventListener('click', () => {
      const category = btn.dataset.galleryFilter;
      for (const chip of galleryButtons) {
        const active = chip === btn;
        chip.classList.toggle('is-active', active);
        chip.setAttribute('aria-pressed', String(active));
      }
      for (const slot of gallerySlots) {
        slot.hidden = category !== 'all' && slot.dataset.category !== category;
      }
    });
  }

  // 3. Milestone quarter filters
  const milestoneButtons = Array.from(document.querySelectorAll('[data-milestone-filter]'));
  const milestoneNotes = Array.from(document.querySelectorAll('#milestone-list .milestone-note'));
  for (const btn of milestoneButtons) {
    btn.addEventListener('click', () => {
      const target = btn.dataset.milestoneFilter;
      for (const chip of milestoneButtons) {
        const active = chip === btn;
        chip.classList.toggle('is-active', active);
        chip.setAttribute('aria-pressed', String(active));
      }
      for (const note of milestoneNotes) {
        note.hidden = target !== 'all' && note.dataset.quarter !== target;
      }
    });
  }

  // 4. Interactive persona tags + taped polaroid sticker switch
  const personaButtons = Array.from(document.querySelectorAll('[data-persona-index]'));
  const personaDetail = document.getElementById('persona-detail');
  const portraitSticker = document.getElementById('portrait-sticker');
  for (const btn of personaButtons) {
    btn.addEventListener('click', () => {
      const idx = btn.dataset.personaIndex || '0';
      for (const tag of personaButtons) {
        const selected = tag === btn;
        tag.classList.toggle('is-selected', selected);
        tag.setAttribute('aria-pressed', String(selected));
      }
      if (portraitSticker) {
        portraitSticker.className = `portrait-sticker sticker-${Number(idx) % 4}`;
      }
      if (personaDetail) {
        const item = btn.dataset.personaItem || '';
        const note = btn.dataset.personaNote || '';
        personaDetail.textContent = '';
        const strong = document.createElement('strong');
        strong.textContent = item;
        personaDetail.append(strong, ` — ${note}`);
      }
    });
  }

  // 5. Native <dialog> lightbox with closedby fallback
  const lightbox = document.getElementById('gallery-lightbox');
  const lightboxImg = document.getElementById('lightbox-image');
  const lightboxTitle = document.getElementById('lightbox-title');
  const lightboxCaption = document.getElementById('lightbox-caption');
  const lightboxDate = document.getElementById('lightbox-date');
  const prevBtn = document.getElementById('lightbox-prev');
  const nextBtn = document.getElementById('lightbox-next');

  if (lightbox && lightboxImg && lightboxTitle && lightboxCaption && lightboxDate) {
    let activeVisibleIdx = 0;

    const visibleTriggers = () =>
      gallerySlots
        .filter((slot) => !slot.hidden)
        .map((slot) => slot.querySelector('.pinned-card'))
        .filter(Boolean);

    const showItem = (triggers, idx) => {
      if (!triggers.length) return;
      activeVisibleIdx = ((idx % triggers.length) + triggers.length) % triggers.length;
      const trigger = triggers[activeVisibleIdx];
      lightboxImg.src = trigger.dataset.src || '';
      lightboxImg.alt = trigger.dataset.alt || '';
      lightboxTitle.textContent = trigger.dataset.title || '';
      lightboxCaption.textContent = trigger.dataset.caption || '';
      lightboxDate.textContent = trigger.dataset.date || '';

      const single = triggers.length <= 1;
      if (prevBtn) prevBtn.disabled = single;
      if (nextBtn) nextBtn.disabled = single;
    };

    for (const slot of gallerySlots) {
      const trigger = slot.querySelector('.pinned-card');
      if (!trigger) continue;
      trigger.addEventListener('click', () => {
        const triggers = visibleTriggers();
        const idx = triggers.indexOf(trigger);
        showItem(triggers, Math.max(0, idx));
        lightbox.showModal();
      });
    }

    prevBtn?.addEventListener('click', () => {
      showItem(visibleTriggers(), activeVisibleIdx - 1);
    });

    nextBtn?.addEventListener('click', () => {
      showItem(visibleTriggers(), activeVisibleIdx + 1);
    });

    lightbox.addEventListener('close', () => {
      lightbox.returnValue = '';
    });

    if (!('closedBy' in HTMLDialogElement.prototype)) {
      const isOutside = (e) => {
        const rect = lightbox.getBoundingClientRect();
        return (
          e.clientX < rect.left ||
          e.clientX > rect.right ||
          e.clientY < rect.top ||
          e.clientY > rect.bottom
        );
      };
      let pressedOutside = false;
      lightbox.addEventListener('pointerdown', (e) => {
        pressedOutside = isOutside(e);
      });
      lightbox.addEventListener('pointerup', (e) => {
        if (pressedOutside && isOutside(e)) {
          lightbox.close();
        }
      });
    }
  }

  // 6. Confetti helper (respects reduced motion)
  const celebrateBtn = document.getElementById('celebrate-btn');
  const celebrateStatus = document.getElementById('celebrate-status');
  const canvas = document.getElementById('confetti-canvas');

  let burstCount = 0;
  let animFrameId = 0;

  const runConfetti = () => {
    if (prefersReducedMotion.matches) return;
    if (!canvas || !(canvas instanceof HTMLCanvasElement)) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    cancelAnimationFrame(animFrameId);
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const width = window.innerWidth;
    const height = window.innerHeight;
    canvas.width = Math.floor(width * dpr);
    canvas.height = Math.floor(height * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);

    const palette = ['#2e8c2e', '#e45faa', '#287dc6', '#db1b1b', '#f0b949'];
    const pieces = Array.from({ length: 56 }, (_, i) => ({
      x: width * 0.5 + (Math.random() - 0.5) * 200,
      y: height * 0.35,
      vx: (Math.random() - 0.5) * 8,
      vy: -Math.random() * 7 - 3,
      size: 6 + (i % 5) * 2,
      color: palette[i % palette.length],
      rotation: Math.random() * Math.PI * 2,
      spin: (Math.random() - 0.5) * 0.2,
      alpha: 1,
    }));

    const tick = () => {
      ctx.clearRect(0, 0, width, height);
      let alive = false;
      for (const p of pieces) {
        p.x += p.vx;
        p.y += p.vy;
        p.vy += 0.24;
        p.rotation += p.spin;
        p.alpha -= 0.012;
        if (p.alpha > 0 && p.y < height + 24) {
          alive = true;
          ctx.save();
          ctx.globalAlpha = Math.max(0, p.alpha);
          ctx.translate(p.x, p.y);
          ctx.rotate(p.rotation);
          ctx.fillStyle = p.color;
          ctx.fillRect(-p.size / 2, -p.size / 4, p.size, p.size / 2);
          ctx.restore();
        }
      }
      if (alive) {
        animFrameId = requestAnimationFrame(tick);
      } else {
        ctx.clearRect(0, 0, width, height);
      }
    };

    animFrameId = requestAnimationFrame(tick);
  };

  celebrateBtn?.addEventListener('click', () => {
    burstCount += 1;
    if (celebrateStatus) {
      celebrateStatus.textContent =
        burstCount === 1
          ? 'happy 1st birthday, mishita! wishing you a colorful year ahead.'
          : `birthday cheer #${burstCount} sent for mishita!`;
    }
    runConfetti();
  });

  // 7. Interactive "water mishita's birthday flower!" (click/keyboard OR pointer drag)
  const canBtn = document.getElementById('watering-can-btn');
  const plantEl = document.getElementById('birthday-plant');
  const dropzoneEl = document.getElementById('plant-dropzone');
  const stageLabel = document.getElementById('plant-stage-label');

  if (canBtn && plantEl && dropzoneEl && stageLabel) {
    let stage = 1;

    const advanceStage = () => {
      stage = stage >= 4 ? 1 : stage + 1;
      plantEl.className = `birthday-plant stage-${stage}`;
      plantEl.dataset.stage = String(stage);
      if (!prefersReducedMotion.matches) {
        plantEl.classList.add('is-boing');
        setTimeout(() => plantEl.classList.remove('is-boing'), 420);
      }
      stageLabel.textContent =
        stage === 4
          ? 'bloom stage 4 of 4 — happy 1st birthday bloom! (tap to start over)'
          : `bloom stage ${stage} of 4 — tap or drag the watering can`;
      if (stage === 4) {
        runConfetti();
      }
    };

    let dragStartX = 0;
    let dragStartY = 0;
    let movedDuringDrag = false;

    const intersectsDropzone = (clientX, clientY) => {
      const r = dropzoneEl.getBoundingClientRect();
      return clientX >= r.left && clientX <= r.right && clientY >= r.top && clientY <= r.bottom;
    };

    canBtn.addEventListener('pointerdown', (e) => {
      if (e.button !== 0 && e.pointerType === 'mouse') return;
      dragStartX = e.clientX;
      dragStartY = e.clientY;
      movedDuringDrag = false;
      canBtn.classList.add('is-dragging');
      canBtn.setPointerCapture(e.pointerId);
    });

    canBtn.addEventListener('pointermove', (e) => {
      if (!canBtn.classList.contains('is-dragging')) return;
      const dx = e.clientX - dragStartX;
      const dy = e.clientY - dragStartY;
      if (Math.hypot(dx, dy) > 8) {
        movedDuringDrag = true;
      }
      canBtn.style.transform = `translate(${dx}px, ${dy}px) rotate(-14deg)`;
      dropzoneEl.classList.toggle('is-drop-target', intersectsDropzone(e.clientX, e.clientY));
    });

    const finishDrag = (e) => {
      if (!canBtn.classList.contains('is-dragging')) return;
      canBtn.classList.remove('is-dragging');
      canBtn.style.transform = '';
      dropzoneEl.classList.remove('is-drop-target');
      if (movedDuringDrag && intersectsDropzone(e.clientX, e.clientY)) {
        advanceStage();
      }
    };

    canBtn.addEventListener('pointerup', finishDrag);
    canBtn.addEventListener('pointercancel', finishDrag);

    canBtn.addEventListener('click', () => {
      if (movedDuringDrag) {
        movedDuringDrag = false;
        return;
      }
      advanceStage();
    });
  }

  // 8. Privacy-friendly Cloudflare KV visitor & page-view counter
  const visitStatsEl = document.getElementById('visit-stats');
  const visitorCountEl = document.getElementById('visitor-count');
  const pageviewCountEl = document.getElementById('pageview-count');

  if (visitStatsEl && visitorCountEl && pageviewCountEl && document.visibilityState !== 'prerender') {
    const VISITOR_KEY = 'mishita_visited_v1';
    let isNewVisitor = false;
    try {
      isNewVisitor = !window.localStorage.getItem(VISITOR_KEY);
    } catch {
      isNewVisitor = false;
    }

    fetch('/api/visits', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ isNewVisitor }),
    })
      .then((res) => (res.ok ? res.json() : null))
      .then((data) => {
        if (!data || data.configured !== true) return;
        const fmt = new Intl.NumberFormat();
        if (typeof data.visitors === 'number') {
          visitorCountEl.textContent = fmt.format(data.visitors);
        }
        if (typeof data.pageViews === 'number') {
          pageviewCountEl.textContent = fmt.format(data.pageViews);
        }
        visitStatsEl.hidden = false;
        if (isNewVisitor) {
          try {
            window.localStorage.setItem(VISITOR_KEY, '1');
          } catch {
            // Ignore storage errors in restricted browsing modes
          }
        }
      })
      .catch(() => {
        // Static-only local previews silently keep the counter hidden
      });
  }
})();
