//! Père Noël, traîneau et rennes: constantes et étincelles.
use crate::atlas_meta::*;
pub(crate) const SLEIGH_K: f32 = 0.42; // échelle du traîneau (pixels d'image -> pixels d'écran); sleigh.png et reindeer_* sont réduits ensemble par tools/atlas
/// Étincelle de la traînée du traîneau.
pub(crate) struct Spark {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) vx: f32,
    pub(crate) vy: f32,
    pub(crate) r: f32,
    pub(crate) life: f32,
}

/// Apparition du TARDIS pendant le thème Doctor Who.
pub(crate) struct TardisAppearance {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) age: f32,
    pub(crate) z: Option<usize>,
}

/// Patrouille de K9 le long d'une barre des tâches.
pub(crate) struct K9Appearance {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) age: f32,
    pub(crate) dir: f32,
    pub(crate) left: f32,
    pub(crate) right: f32,
    pub(crate) z: Option<usize>,
    pub(crate) follow_doctor: bool,
}

#[derive(Clone, Copy)]
pub(crate) enum EnemyKind {
    Dalek,
    Cyberman,
    WeepingAngel,
    Silence,
}

/// Brève apparition d'un ennemi sur la barre des tâches.
pub(crate) struct EnemyAppearance {
    pub(crate) kind: EnemyKind,
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) age: f32,
    pub(crate) z: Option<usize>,
    pub(crate) dir: f32,
    pub(crate) left: f32,
    pub(crate) right: f32,
    /// Les Anges et le Silence restent invisibles jusqu'à pouvoir réapparaître ailleurs.
    pub(crate) unseen: bool,
}

/// Brève apparition d'un Docteur; les indices correspondent à `Sprites::doctors`.
pub(crate) struct DoctorAppearance {
    pub(crate) index: usize,
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) age: f32,
    pub(crate) z: Option<usize>,
}

pub(crate) const SANTA_K: f32 = 81.0 / SANTA_WALK.h; // père Noël (images de marche): ≈ 81 px de haut à l'écran
pub(crate) const SANTA_STRIDE: f32 = 80.0; // distance parcourue pendant un cycle complet de 8 images
pub(crate) const SANTA_SPEED: f32 = 120.0;
pub(crate) const DEER_DS: f32 = 1.0; // taille des rennes par rapport au traîneau (mêmes proportions que dans les planches)
