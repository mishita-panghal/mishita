(() => {
  const prefersReducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)');

  // 1. Dynamic celebratory days/age counter from ISO birth date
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

  // 2. Milestone quarter filters
  const milestoneButtons = Array.from(document.querySelectorAll('[data-milestone-filter]'));
  const milestoneCards = Array.from(document.querySelectorAll('#milestone-list .milestone-card'));
  for (const btn of milestoneButtons) {
    btn.addEventListener('click', () => {
      const target = btn.dataset.milestoneFilter;
      for (const chip of milestoneButtons) {
        const active = chip === btn;
        chip.classList.toggle('is-active', active);
        chip.setAttribute('aria-pressed', String(active));
      }
      for (const card of milestoneCards) {
        card.hidden = target !== 'all' && card.dataset.quarter !== target;
      }
    });
  }

  // 3. Gallery category filters
  const galleryButtons = Array.from(document.querySelectorAll('[data-gallery-filter]'));
  const galleryCards = Array.from(document.querySelectorAll('#gallery-list .gallery-card'));
  for (const btn of galleryButtons) {
    btn.addEventListener('click', () => {
      const category = btn.dataset.galleryFilter;
      for (const chip of galleryButtons) {
        const active = chip === btn;
        chip.classList.toggle('is-active', active);
        chip.setAttribute('aria-pressed', String(active));
      }
      for (const card of galleryCards) {
        card.hidden = category !== 'all' && card.dataset.category !== category;
      }
    });
  }

  // 4. Native <dialog> lightbox with closedby fallback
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
      galleryCards
        .filter((card) => !card.hidden)
        .map((card) => card.querySelector('.gallery-trigger'))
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

    for (const card of galleryCards) {
      const trigger = card.querySelector('.gallery-trigger');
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

    // Progressive fallback for browsers lacking <dialog closedby="any">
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

  // 5. Birthday celebration burst (respects reduced motion)
  const celebrateBtn = document.getElementById('celebrate-btn');
  const celebrateStatus = document.getElementById('celebrate-status');
  const canvas = document.getElementById('confetti-canvas');

  let burstCount = 0;
  let animFrameId = 0;

  const runConfetti = () => {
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

    const palette = ['#a83b56', '#f6cf78', '#7bb393', '#f3b6b0', '#e59a54'];
    const pieces = Array.from({ length: 56 }, (_, i) => ({
      x: width * 0.5 + (Math.random() - 0.5) * 180,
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
          ? 'Happy 1st Birthday, Mishita! Wishing you a magical year ahead.'
          : `Cheer #${burstCount} sent for Mishita's 1st birthday!`;
    }
    if (!prefersReducedMotion.matches) {
      runConfetti();
    }
  });
})();
