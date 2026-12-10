//! Simulation: fenêtres, neige, personnages.
use crate::prelude::*;

impl App {
    pub(crate) fn is_rendering(&self) -> bool {
        self.active && self.surfaces.iter().any(|s| !s.hidden)
    }

    /// Mémorise qu'un Ange ou le Silence est passé hors de vue, même pendant le plein écran.
    fn mark_hidden_enemy(&mut self) {
        if let Some(enemy) = self.enemy.as_mut() {
            if matches!(enemy.kind, EnemyKind::WeepingAngel | EnemyKind::Silence) {
                let behind_window = covered(&self.wins, enemy.z, enemy.x, enemy.y - 70.0);
                let behind_fullscreen = self.surfaces.iter().any(|s| {
                    s.hidden
                        && enemy.x >= s.rect.0
                        && enemy.x < s.rect.2
                        && enemy.y >= s.rect.1
                        && enemy.y < s.rect.3
                });
                enemy.unseen |= behind_window || behind_fullscreen;
            }
        }
    }

    /// Nombre de particules actives, multiplié par la surface totale des écrans.
    pub(crate) fn particle_count(&self) -> usize {
        ((PARTICLE_COUNTS[self.cfg.particles.min(3)] as f32 * self.density) as usize)
            .min(PARTICLE_POOL)
    }

    /// Étendue horizontale du « terrain »: toutes les barres des tâches mises bout à bout.
    pub(crate) fn taskbar_span(&self) -> Option<(f32, f32)> {
        let mut it = self
            .anchors
            .iter()
            .filter(|(k, _)| **k <= 0)
            .map(|(_, a)| (a.l, a.r));
        let first = it.next()?;
        Some(it.fold(first, |(l, r), (al, ar)| (l.min(al), r.max(ar))))
    }

    /// Barre des tâches qui porte le point d'abscisse x (le terrain peut être sur plusieurs écrans).
    pub(crate) fn taskbar_at(&self, x: f32) -> Option<&Anchor> {
        self.anchors
            .iter()
            .filter(|(k, _)| **k <= 0)
            .map(|(_, a)| a)
            .find(|a| x >= a.l && x < a.r)
    }

    /// Barre des tâches sous le père Noël en `x`: celle qui porte le point, sinon (jonction, vide entre deux écrans) la plus proche.
    pub(crate) fn ground_bar(&self, x: f32) -> Option<&Anchor> {
        let bars = || {
            self.live_anchors()
                .filter(|(k, _)| **k <= 0)
                .map(|(_, a)| a)
        };
        bars().find(|a| x >= a.l && x < a.r).or_else(|| {
            bars().min_by(|a, b| (a.l - x).max(x - a.r).total_cmp(&(b.l - x).max(x - b.r)))
        })
    }

    /// Barres des tâches: clé 0 = celle de l'écran principal, clé négative (-hwnd) = celles des autres écrans.
    pub(crate) fn update_taskbar(&mut self) {
        let mut live: Vec<isize> = Vec::new();
        unsafe {
            if let Ok(tb) = FindWindowW(w!("Shell_TrayWnd"), None) {
                if self.set_taskbar(0, tb) {
                    live.push(0);
                }
            }
            let mut prev = HWND::default();
            while let Ok(tb) = FindWindowExW(None, prev, w!("Shell_SecondaryTrayWnd"), None) {
                if tb.0.is_null() {
                    break;
                }
                let key = -(tb.0 as isize);
                if self.set_taskbar(key, tb) {
                    live.push(key);
                }
                prev = tb;
            }
        }
        // Barre masquée ou débranchée: plus d'accumulation.
        self.anchors.retain(|k, _| *k > 0 || live.contains(k));
        // Le plan de décoration suit la longueur du terrain.
        if let Some((l, r)) = self.taskbar_span() {
            if ((r - l) - self.tb_plan_len).abs() > 0.5 {
                self.tb_plan = plan_terrain(r - l);
                self.tb_plan_len = r - l;
            }
        }
    }

    /// Met à jour l'ancre d'une barre des tâches posée en bas de son écran. Faux si elle est masquée ou ailleurs.
    unsafe fn set_taskbar(&mut self, key: isize, tb: HWND) -> bool {
        let mut r = RECT::default();
        if GetWindowRect(tb, &mut r).is_err() || r.left >= r.right {
            return false;
        }
        let Some(m) = self.monitor_at(
            (r.left + r.right) as f32 / 2.0,
            (r.top + r.bottom) as f32 / 2.0,
        ) else {
            return false;
        };
        let top = r.top as f32;
        if !(top < m.3 - 2.0 && top > m.1 + (m.3 - m.1) * 0.5) {
            return false;
        }
        let a = self.anchors.entry(key).or_insert(Anchor::new());
        a.set_geometry(r.left as f32, top, r.right as f32);
        a.still = 99.0; // la barre ne bouge pas: couche de neige dès le départ
        true
    }

    /// Ancres visibles: celles d'une fenêtre momentanément absente ne se dessinent pas et ne reçoivent pas de neige.
    pub(crate) fn live_anchors(&self) -> impl Iterator<Item = (&isize, &Anchor)> {
        self.anchors.iter().filter(|(_, a)| a.present())
    }

    /// Réénumère les fenêtres (ordre d'affichage) et crée/supprime les Ancres.
    pub(crate) fn refresh_windows(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_refresh).as_secs_f32().min(1.0);
        self.last_refresh = now;
        self.refresh_windows_dt(dt);
    }

    /// `dt` = temps écoulé depuis la précédente énumération (pour le délai de grâce des fenêtres absentes).
    pub(crate) fn refresh_windows_dt(&mut self, dt: f32) {
        ENUM_WINS.with(|w| w.borrow_mut().clear());
        TASKBAR_Z.with(|z| z.set(None));
        SEC_TB_Z.with(|z| z.borrow_mut().clear());
        unsafe {
            let _ = EnumWindows(Some(enum_cb), LPARAM(0));
        }
        self.wins = ENUM_WINS.with(|w| std::mem::take(&mut *w.borrow_mut()));
        let mut keep = vec![0isize];
        for (z, w) in self.wins.iter().enumerate() {
            // Place pour le tas au-dessus de la fenêtre.
            // La fenêtre doit avoir de la place au-dessus d'elle sur son écran pour recevoir un tas.
            let mtop = self.monitor_at((w.l + w.r) / 2.0, w.t + 1.0).map(|m| m.1);
            if w.snowy && mtop.is_some_and(|mt| w.t > mt + PILE_MAXS[self.cfg.pile.min(2)] + 4.0) {
                keep.push(w.hwnd);
                // Décoration tirée une seule fois, à la création de la fenêtre, en évitant celles déjà utilisées.
                let fresh = !self.anchors.contains_key(&w.hwnd);
                let pick = if fresh {
                    let n = SCENES.len() + ACCENTS.len();
                    let used: Vec<usize> = self
                        .anchors
                        .iter()
                        .filter(|(k, _)| **k > 0)
                        .map(|(_, a)| a.kind)
                        .collect();
                    let free: Vec<usize> = (0..n).filter(|k| !used.contains(k)).collect();
                    let kind = if free.is_empty() {
                        (self.rng.next() * n as f32) as usize % n
                    } else {
                        free[(self.rng.next() * free.len() as f32) as usize % free.len()]
                    };
                    (
                        kind,
                        (self.rng.next() * 1000.0) as u32,
                        self.rng.next() < 0.5,
                        56.0 + self.rng.next() * 16.0,
                    )
                } else {
                    (0, 0, false, 0.0)
                };
                let a = self.anchors.entry(w.hwnd).or_insert(Anchor::new());
                a.set_geometry(w.l, w.t, w.r);
                a.z = Some(z);
                if a.seed == 0 {
                    a.seed = ((w.hwnd as u32).wrapping_mul(2654435761) ^ self.salt) | 1;
                    (a.kind, a.variant, a.left, a.hh) = pick;
                }
            }
        }
        expire_anchors(&mut self.anchors, &keep, dt);
        let tz = TASKBAR_Z.with(|z| z.get());
        if let Some(a) = self.anchors.get_mut(&0) {
            a.z = tz;
        }
        let sec = SEC_TB_Z.with(|z| z.borrow().clone());
        for (k, a) in self.anchors.iter_mut().filter(|(k, _)| **k < 0) {
            a.z = sec.iter().find(|(h, _)| *h == -*k).map(|(_, z)| *z);
        }
    }

    /// Suit les fenêtres suivies; si l'une bouge, sa neige se détache.
    pub(crate) fn track_windows(&mut self, dt: f32) {
        for w in self.wins.iter_mut().filter(|w| w.snowy) {
            let Some((l, t, r, b)) = frame_bounds(HWND(w.hwnd as *mut _)) else {
                continue;
            };
            (w.l, w.t, w.r, w.b) = (l, t, r, b);
            if let Some(a) = self.anchors.get_mut(&w.hwnd) {
                a.set_geometry(l, t, r);
                if !a.px.is_nan() && (l - a.px).abs() + (t - a.py).abs() > 1.0 {
                    shake_off(a, &mut self.debris, &mut self.rng);
                    a.still = 0.0;
                } else {
                    a.still += dt;
                }
                (a.px, a.py) = (l, t);
            }
        }
    }

    pub(crate) fn tick(&mut self) {
        // Écran branché, débranché ou réorganisé: on refait les overlays.
        if REBUILD.with(|r| r.replace(false)) && self.layout_changed() {
            if let Err(e) = self.rebuild_surfaces() {
                let _ = std::fs::write("sneakyxmas.log", format!("rebuild: {e:?}\n"));
                // Échec (écrans en cours de changement): sans overlay la boucle ralentit à 4 Hz, on réessaie ainsi.
                self.drop_surfaces();
                REBUILD.with(|r| r.set(true));
            }
        }
        self.ticks += 1;
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f32().min(0.1);
        self.last = now;

        // Mode plein écran / écran verrouillé: on masque et on ne dessine plus.
        if now.duration_since(self.last_fs_check).as_secs_f32() >= 0.5 {
            self.last_fs_check = now;
            // Un écran occupé par une application plein écran est masqué; les autres continuent.
            // Les fenêtres sont relues ici aussi (même quand tout est masqué), sinon on ne verrait jamais la fin du plein écran.
            self.refresh_windows();
            let fs = fullscreen_monitor(self.hwnd);
            let mut changed = false;
            for s in &mut self.surfaces {
                // Plein écran: l'application au premier plan, ou n'importe quelle fenêtre visible qui recouvre tout l'écran
                // (une vidéo en plein écran qui n'a pas le focus, par exemple parce qu'on travaille sur un autre écran).
                let by_fg = fs.is_some_and(|m| {
                    (m.left == 0 && m.top == 0 && m.right == 0 && m.bottom == 0)
                        || (m.left as f32, m.top as f32, m.right as f32, m.bottom as f32) == s.rect
                });
                let (l, t, r, b) = s.rect;
                let by_window = self
                    .wins
                    .iter()
                    .any(|w| hides_overlay((w.l, w.t, w.r, w.b), (l, t, r, b), w.normal_max));
                let hide = by_fg || by_window;
                if hide != s.hidden {
                    s.hidden = hide;
                    changed = true;
                }
            }
            if changed {
                self.apply_visibility();
            }
        }
        if !self.is_rendering() {
            if self.cfg.theme == Theme::DoctorWho {
                self.mark_hidden_enemy();
            }
            self.abandon_activity();
            self.pending = None;
            return;
        }
        if self.ticks % 30 == 0 {
            self.update_taskbar();
        }
        if self.ticks % 3 == 0 || self.wins.is_empty() {
            self.refresh_windows();
        }
        self.track_windows(dt);
        // Les décorations d'une fenêtre apparaissent en fondu quand elle est immobile.
        for a in self.anchors.values_mut() {
            let target = if a.still > 0.25 { 1.0 } else { 0.0 };
            let step = 3.0 * dt;
            a.deco += (target - a.deco).clamp(-step, step);
        }

        self.t += dt;
        self.update_characters(dt);
        let nparticles = self.particle_count();
        if self.cfg.theme == Theme::DoctorWho {
            self.update_vortex(dt, nparticles);
        } else {
            let (vx, vy, vw, vh) = (self.vx, self.vy, self.w, self.h);
            for f in self.particles.iter_mut().take(nparticles) {
                let prev_y = f.y;
                f.y += f.speed * dt;
                f.x += (self.t * 0.8 + f.phase).sin() * 20.0 * dt;
                let mut landed = false;
                for (key, a) in self.anchors.iter_mut().filter(|(_, a)| a.present()) {
                    let Some(c) = a.col(f.x) else { continue };
                    let level = a.t - a.pile[c];
                    let is_taskbar = *key <= 0;
                    // Fenêtre: le flocon doit arriver d'au-dessus du bord, loin des coins.
                    // Barre des tâches: tout flocon qui atteint le tas se pose (sinon il traverserait la barre).
                    let from_above = prev_y + f.r <= level + 1.0;
                    let reaches =
                        f.y + f.r >= level && (from_above || (is_taskbar && f.y < a.t + 60.0));
                    let away_from_corner = is_taskbar || (f.x - a.l > 8.0 && a.r - f.x > 8.0);
                    if reaches && away_from_corner && !covered(&self.wins, a.z, f.x, a.t - 1.0) {
                        // Une bosse arrondie (gaussienne) plutôt qu'une colonne: le tas grossit en douceur.
                        let rad = (BUMP_SIGMA * 2.6) as i32;
                        for d in -rad..=rad {
                            let idx = c as i32 + d;
                            if idx >= 0 && (idx as usize) < a.pile.len() {
                                let wgt =
                                    (-((d * d) as f32) / (2.0 * BUMP_SIGMA * BUMP_SIGMA)).exp();
                                a.pile[idx as usize] = (a.pile[idx as usize] + BUMP_AMP * wgt)
                                    .min(PILE_MAXS[self.cfg.pile.min(2)]);
                            }
                        }
                        landed = true;
                        break;
                    }
                }
                if landed || f.y > vy + vh + 5.0 {
                    f.y = vy - 5.0;
                    f.x = vx + self.rng.next() * vw;
                }
            }
            // Angle d'éboulement: la neige ne tient pas en pente raide, elle glisse vers le côté plus bas.
            for a in self.anchors.values_mut() {
                let n = a.pile.len();
                for _ in 0..2 {
                    for i in 0..n.saturating_sub(1) {
                        let d = a.pile[i] - a.pile[i + 1];
                        if d > REPOSE {
                            let m = (d - REPOSE) * 0.5;
                            a.pile[i] -= m;
                            a.pile[i + 1] += m;
                        } else if d < -REPOSE {
                            let m = (-d - REPOSE) * 0.5;
                            a.pile[i] += m;
                            a.pile[i + 1] -= m;
                        }
                    }
                }
            }
            // Fine couche de neige de départ: elle revient peu après qu'une fenêtre se soit arrêtée.
            // Sous la cheminée ou le renne (Éruption), le Tas est creusé et la couche de départ ne revient pas.
            let hole = self.act.as_ref().and_then(|a| a.hole().map(|h| (a.key, h)));
            for (key, a) in self.anchors.iter_mut() {
                let scale = ((a.still - 0.3) / 1.5).clamp(0.0, 1.0);
                let sd = a.seed | 1;
                let hole = hole.filter(|(k, _)| k == key).map(|(_, h)| h);
                for (i, h) in a.pile.iter_mut().enumerate() {
                    if let Some((hx, hw)) = hole {
                        let v = ((a.l + i as f32 * COL_W - hx).abs()) / hw.max(0.01);
                        if v < 1.0 {
                            *h = h.min(HOLE_WALL * v * v);
                            continue;
                        }
                    }
                    let f = floor_h(sd, i) * scale;
                    if *h < f {
                        *h = f;
                    }
                }
            }
            // Chute des paquets de neige détachés.
            for d in &mut self.debris {
                d.vy += 900.0 * dt;
                d.x += d.vx * dt;
                d.y += d.vy * dt;
                d.a -= 1.1 * dt;
            }
            let bottom = self.vy + self.h;
            self.debris.retain(|d| d.a > 0.0 && d.y < bottom);
        }
        if let Err(e) = self.draw() {
            // Une erreur de dessin ne doit jamais faire tourner la boucle à vide: on trace une fois.
            if !self.draw_failed {
                self.draw_failed = true;
                let _ = std::fs::write("sneakyxmas.log", format!("draw: {e:?}\n"));
            }
            // Périphérique graphique perdu (pilote, veille, bureau à distance): on recrée tout au lieu de rester figé.
            if is_device_lost(&e) {
                if let Err(e2) = self.recover_device() {
                    let _ = std::fs::write("sneakyxmas.log", format!("recover: {e2:?}\n"));
                    std::thread::sleep(std::time::Duration::from_millis(500));
                }
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(33));
        }
    }

    /// Les particules du vortex suivent des orbites lentes autour du bureau virtuel.
    fn update_vortex(&mut self, dt: f32, count: usize) {
        if !self.vortex_ready {
            for f in &mut self.particles {
                f.x = self.vx + self.rng.next() * self.w;
                f.y = self.vy + self.rng.next() * self.h;
            }
            self.vortex_ready = true;
        }
        let (cx, cy) = (self.vx + self.w * 0.5, self.vy + self.h * 0.5);
        let (left, top, right, bottom) = (
            self.vx - 30.0,
            self.vy - 30.0,
            self.vx + self.w + 30.0,
            self.vy + self.h + 30.0,
        );
        for f in self.particles.iter_mut().take(count) {
            let omega = (0.10 + f.speed * 0.0015) * dt;
            let (dx, dy) = (f.x - cx, f.y - cy);
            let (sin, cos) = omega.sin_cos();
            f.x = cx + dx * cos - dy * sin;
            f.y = cy + dx * sin + dy * cos;
            if f.x < left {
                f.x = right;
            }
            if f.x > right {
                f.x = left;
            }
            if f.y < top {
                f.y = bottom;
            }
            if f.y > bottom {
                f.y = top;
            }
        }
    }

    /// Père Noël qui marche sur la barre des tâches, traîneau qui traverse le haut de l'écran.
    pub(crate) fn update_characters(&mut self, dt: f32) {
        if self.cfg.theme == Theme::DoctorWho {
            self.act = None;
            self.pending = None;
            self.sleigh = None;
            self.update_tardis(dt);
            self.update_k9(dt);
            self.update_enemy(dt);
            self.update_doctor(dt);
            return;
        }
        self.update_activity(dt);
        match self.sleigh {
            Some((x, dir)) => {
                let nx = x + dir * (self.w + 1000.0) / 11.0 * dt;
                if nx < self.vx - 520.0 || nx > self.vx + self.w + 520.0 {
                    self.sleigh = None;
                    self.next_sleigh =
                        self.t + (240.0 + self.rng.next() * 120.0) * FREQ_MUL[self.cfg.freq.min(2)];
                } else {
                    self.sleigh = Some((nx, dir));
                }
            }
            None if self.t >= self.next_sleigh
                && (self.cfg.auto_chars || self.next_sleigh == 0.0) =>
            {
                let dir = if self.rng.next() < 0.5 { 1.0 } else { -1.0 };
                self.sleigh = Some((
                    if dir > 0.0 {
                        self.vx - 500.0
                    } else {
                        self.vx + self.w + 500.0
                    },
                    dir,
                ));
            }
            None => {}
        }
        // Traînée d'étincelles derrière le traîneau.
        if let Some((x, dir)) = self.sleigh {
            let y = self.sleigh_y();
            self.spark_acc += dt;
            while self.spark_acc > 0.02 {
                self.spark_acc -= 0.02;
                if self.sparks.len() < 400 {
                    self.sparks.push(Spark {
                        x: x + (self.rng.next() - 0.5) * 14.0,
                        y: y + 90.0 + self.rng.next() * 70.0,
                        vx: -dir * (30.0 + self.rng.next() * 70.0),
                        vy: (self.rng.next() - 0.3) * 40.0,
                        r: 1.2 + self.rng.next() * 2.6,
                        life: 1.0,
                    });
                }
            }
        } else {
            self.spark_acc = 0.0;
        }
        for sp in &mut self.sparks {
            sp.x += sp.vx * dt;
            sp.y += sp.vy * dt;
            sp.vy += 25.0 * dt;
            sp.life -= 0.9 * dt;
        }
        self.sparks.retain(|sp| sp.life > 0.0);
    }

    fn update_tardis(&mut self, dt: f32) {
        let expired = if let Some(tardis) = self.tardis.as_mut() {
            tardis.age += dt;
            tardis.age >= 11.0
        } else {
            false
        };
        if expired {
            self.tardis = None;
        }
        if self.tardis.is_some()
            || (!self.tardis_requested && (!self.cfg.auto_chars || self.t < self.next_tardis))
        {
            return;
        }
        self.tardis_requested = false;

        let bars: Vec<(f32, f32, f32, Option<usize>)> = self
            .anchors
            .iter()
            .filter(|(key, anchor)| **key <= 0 && anchor.present() && anchor.r - anchor.l > 300.0)
            .map(|(_, anchor)| (anchor.l, anchor.r, anchor.t, anchor.z))
            .collect();
        for _ in 0..bars.len().min(8) {
            if bars.is_empty() {
                break;
            }
            let i = (self.rng.next() * bars.len() as f32) as usize % bars.len();
            let (left, right, base_y, z) = bars[i];
            let x = left + 110.0 + self.rng.next() * (right - left - 220.0);
            let y = base_y + 2.0;
            let visible = self.surfaces.iter().any(|s| {
                !s.hidden && x >= s.rect.0 && x <= s.rect.2 && y >= s.rect.1 && y <= s.rect.3
            });
            if visible && !covered(&self.wins, z, x, y - 100.0) {
                self.tardis = Some(TardisAppearance { x, y, age: 0.0, z });
                break;
            }
        }
        self.next_tardis =
            self.t + (210.0 + self.rng.next() * 210.0) * FREQ_MUL[self.cfg.freq.min(2)];
    }

    fn update_k9(&mut self, dt: f32) {
        let doctor_target = self.doctor.as_ref().map(|doctor| (doctor.x - 70.0, doctor.y));
        if let Some(k9) = self.k9.as_mut() {
            k9.age += dt;
            if k9.follow_doctor {
                if let Some((target_x, target_y)) = doctor_target {
                    k9.x += (target_x - k9.x).clamp(-100.0 * dt, 100.0 * dt);
                    k9.y = target_y;
                    k9.dir = 1.0;
                } else {
                    k9.follow_doctor = false;
                }
            }
            if !k9.follow_doctor {
                k9.x += k9.dir * 82.0 * dt;
                if k9.x < k9.left || k9.x > k9.right {
                    k9.dir = -k9.dir;
                    k9.x = k9.x.clamp(k9.left, k9.right);
                }
            }
            if k9.age >= 16.0 {
                self.k9 = None;
            }
        }
        if self.k9.is_some()
            || (!self.k9_requested && (!self.cfg.auto_chars || self.t < self.next_k9))
        {
            return;
        }
        self.k9_requested = false;
        let bars: Vec<(f32, f32, f32, Option<usize>)> = self
            .anchors
            .iter()
            .filter(|(key, anchor)| **key <= 0 && anchor.present() && anchor.r - anchor.l > 300.0)
            .map(|(_, anchor)| (anchor.l, anchor.r, anchor.t, anchor.z))
            .collect();
        for _ in 0..bars.len().min(8) {
            if bars.is_empty() {
                break;
            }
            let i = (self.rng.next() * bars.len() as f32) as usize % bars.len();
            let (left, right, y, z) = bars[i];
            let dir = if self.rng.next() < 0.5 { -1.0 } else { 1.0 };
            let x = if dir > 0.0 { left + 50.0 } else { right - 50.0 };
            let visible = self.surfaces.iter().any(|s| {
                !s.hidden && x >= s.rect.0 && x <= s.rect.2 && y >= s.rect.1 && y <= s.rect.3
            });
            if visible && !covered(&self.wins, z, x, y - 25.0) {
                self.k9 = Some(K9Appearance {
                    x,
                    y: y + 1.0,
                    age: 0.0,
                    dir,
                    left: left + 40.0,
                    right: right - 40.0,
                    z,
                    follow_doctor: false,
                });
                break;
            }
        }
        self.next_k9 = self.t + (75.0 + self.rng.next() * 90.0) * FREQ_MUL[self.cfg.freq.min(2)];
    }

    fn update_enemy(&mut self, dt: f32) {
        let mut relocate_from = None;
        let mut expired = false;
        if let Some(enemy) = self.enemy.as_mut() {
            let special = matches!(enemy.kind, EnemyKind::WeepingAngel | EnemyKind::Silence);
            let hidden_by_window = covered(&self.wins, enemy.z, enemy.x, enemy.y - 70.0);
            let hidden_by_fullscreen = self.surfaces.iter().any(|s| {
                s.hidden
                    && enemy.x >= s.rect.0
                    && enemy.x < s.rect.2
                    && enemy.y >= s.rect.1
                    && enemy.y < s.rect.3
            });
            let hidden_now = hidden_by_window || hidden_by_fullscreen;
            if special && hidden_now {
                enemy.unseen = true;
            } else if special && enemy.unseen {
                relocate_from = Some((enemy.x, enemy.y));
            }
            if !special || !enemy.unseen {
                enemy.age += dt;
                let speed = match enemy.kind {
                    EnemyKind::Dalek => 48.0,
                    EnemyKind::Cyberman => 34.0,
                    EnemyKind::WeepingAngel | EnemyKind::Silence => 0.0,
                };
                if speed > 0.0 {
                    enemy.x += enemy.dir * speed * dt;
                    let left = enemy.left + 130.0;
                    let right = enemy.right - 130.0;
                    if enemy.x < left || enemy.x > right {
                        enemy.dir = -enemy.dir;
                        enemy.x = enemy.x.clamp(left, right);
                    }
                }
            }
            expired = enemy.age >= 10.0;
        }
        if expired {
            self.enemy = None;
        } else if let Some(origin) = relocate_from {
            if let Some((x, y, z, left, right)) = self.random_taskbar_spot(Some(origin)) {
                if let Some(enemy) = self.enemy.as_mut() {
                    enemy.x = x;
                    enemy.y = y;
                    enemy.z = z;
                    enemy.left = left;
                    enemy.right = right;
                    enemy.unseen = false;
                }
            }
        }
        if self.enemy.is_some()
            || (!self.enemy_requested && (!self.cfg.auto_chars || self.t < self.next_enemy))
        {
            return;
        }
        self.enemy_requested = false;
        let kind = match (self.rng.next() * 4.0) as usize {
            0 => EnemyKind::Dalek,
            1 => EnemyKind::Cyberman,
            2 => EnemyKind::WeepingAngel,
            _ => EnemyKind::Silence,
        };
        if let Some((x, y, z, left, right)) = self.random_taskbar_spot(None) {
            self.enemy = Some(EnemyAppearance {
                kind,
                x,
                y,
                age: 0.0,
                z,
                dir: if self.rng.next() < 0.5 { -1.0 } else { 1.0 },
                left,
                right,
                unseen: false,
            });
        }
        self.next_enemy =
            self.t + (180.0 + self.rng.next() * 180.0) * FREQ_MUL[self.cfg.freq.min(2)];
    }

    /// Choisit un point visible sur une barre des tâches, éventuellement éloigné d'une apparition.
    fn random_taskbar_spot(
        &mut self,
        avoid: Option<(f32, f32)>,
    ) -> Option<(f32, f32, Option<usize>, f32, f32)> {
        let bars: Vec<(f32, f32, f32, Option<usize>)> = self
            .anchors
            .iter()
            .filter(|(key, anchor)| **key <= 0 && anchor.present() && anchor.r - anchor.l > 300.0)
            .map(|(_, anchor)| (anchor.l, anchor.r, anchor.t, anchor.z))
            .collect();
        for _ in 0..bars.len().min(12) {
            if bars.is_empty() {
                return None;
            }
            let i = (self.rng.next() * bars.len() as f32) as usize % bars.len();
            let (left, right, base_y, z) = bars[i];
            let x = left + 120.0 + self.rng.next() * (right - left - 240.0);
            let y = base_y + 1.0;
            let visible = self.surfaces.iter().any(|s| {
                !s.hidden && x >= s.rect.0 && x <= s.rect.2 && y >= s.rect.1 && y <= s.rect.3
            });
            let far_enough = avoid.map_or(true, |(ox, oy)| {
                let dx = x - ox;
                let dy = y - oy;
                dx * dx + dy * dy >= 220.0 * 220.0
            });
            if visible && far_enough && !covered(&self.wins, z, x, y - 70.0) {
                return Some((x, y, z, left, right));
            }
        }
        None
    }

    fn update_doctor(&mut self, dt: f32) {
        if let Some(doctor) = self.doctor.as_mut() {
            doctor.age += dt;
            if doctor.age >= 12.0 {
                self.doctor = None;
            }
        }
        if self.doctor.is_some()
            || (!self.doctor_requested && (!self.cfg.auto_chars || self.t < self.next_doctor))
        {
            return;
        }
        self.doctor_requested = false;
        let bars: Vec<(f32, f32, f32, Option<usize>)> = self
            .anchors
            .iter()
            .filter(|(key, anchor)| **key <= 0 && anchor.present() && anchor.r - anchor.l > 300.0)
            .map(|(_, anchor)| (anchor.l, anchor.r, anchor.t, anchor.z))
            .collect();
        for _ in 0..bars.len().min(8) {
            if bars.is_empty() {
                break;
            }
            let i = (self.rng.next() * bars.len() as f32) as usize % bars.len();
            let (left, right, y, z) = bars[i];
            let x = left + 110.0 + self.rng.next() * (right - left - 220.0);
            let visible = self.surfaces.iter().any(|s| {
                !s.hidden && x >= s.rect.0 && x <= s.rect.2 && y >= s.rect.1 && y <= s.rect.3
            });
            if visible && !covered(&self.wins, z, x, y - 70.0) {
                self.doctor = Some(DoctorAppearance {
                    index: (self.rng.next() * self.spr.doctors.len() as f32) as usize,
                    x,
                    y: y + 1.0,
                    age: 0.0,
                    z,
                });
                if self.k9.is_none() && self.rng.next() < 0.4 {
                    let k9_x = if x - 70.0 >= left + 40.0 {
                        x - 70.0
                    } else {
                        x + 70.0
                    };
                    if k9_x <= right - 40.0 && !covered(&self.wins, z, k9_x, y - 25.0) {
                        self.k9 = Some(K9Appearance {
                            x: k9_x,
                            y: y + 1.0,
                            age: 0.0,
                            dir: if k9_x < x { 1.0 } else { -1.0 },
                            left: left + 40.0,
                            right: right - 40.0,
                            z,
                            follow_doctor: true,
                        });
                    }
                }
                break;
            }
        }
        self.next_doctor =
            self.t + (110.0 + self.rng.next() * 110.0) * FREQ_MUL[self.cfg.freq.min(2)];
    }

    pub(crate) fn sleigh_y(&self) -> f32 {
        // Le traîneau vole en haut de l'écran principal.
        self.pm.1 + (self.pm.3 - self.pm.1) * 0.12 + (self.t * 2.2).sin() * 10.0
    }
}
