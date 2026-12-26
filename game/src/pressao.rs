//! O botão "afunda" quando o dedo encosta: encolhe um pouco e volta depois que o dedo sai.

use crate::layout::Rect;

/// Tamanho do botão apertado (1 é o normal).
pub const ESCALA_APERTADO: f32 = 0.97;
/// Um toque muito rápido também precisa ser visto: fica afundado pelo menos este tempo.
const MINIMO_MS: f32 = 100.0;
/// Quanto leva para voltar ao tamanho normal.
const VOLTA_MS: f32 = 120.0;

/// O último botão apertado e há quanto tempo.
#[derive(Default)]
pub struct Pressao {
    area: Option<Rect>,
    idade_ms: f32,
    /// A idade que tinha quando o dedo saiu (`None`: o dedo ainda está nele).
    solto_em_ms: Option<f32>,
}

impl Pressao {
    pub fn apertar(&mut self, area: Rect) {
        *self = Pressao { area: Some(area), idade_ms: 0.0, solto_em_ms: None };
    }

    pub fn soltar(&mut self) {
        if self.area.is_some() && self.solto_em_ms.is_none() {
            self.solto_em_ms = Some(self.idade_ms);
        }
    }

    pub fn avancar(&mut self, dt_ms: f32) {
        // `max` também troca NaN por 0.
        self.idade_ms = (self.idade_ms + dt_ms.max(0.0)).min(1e9);
        if self.atual().is_none() {
            *self = Pressao::default();
        }
    }

    /// O botão afundado agora e a escala dele; `None` se nenhum.
    pub fn atual(&self) -> Option<(Rect, f32)> {
        let area = self.area?;
        let Some(solto_em) = self.solto_em_ms else { return Some((area, ESCALA_APERTADO)) };
        let volta = ((self.idade_ms - solto_em.max(MINIMO_MS)) / VOLTA_MS).clamp(0.0, 1.0);
        if volta >= 1.0 {
            return None;
        }
        // Começa rápido e termina devagar.
        let suave = 1.0 - (1.0 - volta).powi(3);
        Some((area, ESCALA_APERTADO + (1.0 - ESCALA_APERTADO) * suave))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOTAO: Rect = Rect { x: 10.0, y: 20.0, w: 100.0, h: 40.0 };

    fn escala(p: &Pressao) -> f32 {
        p.atual().map_or(1.0, |(_, escala)| escala)
    }

    #[test]
    fn afunda_na_hora_e_fica_enquanto_o_dedo_esta_nele() {
        let mut p = Pressao::default();
        assert_eq!(p.atual(), None);
        p.apertar(BOTAO);
        assert_eq!(p.atual(), Some((BOTAO, ESCALA_APERTADO)));
        p.avancar(5_000.0);
        assert_eq!(escala(&p), ESCALA_APERTADO);
    }

    #[test]
    fn toque_rapido_fica_visivel_por_100ms_e_depois_volta() {
        let mut p = Pressao::default();
        p.apertar(BOTAO);
        p.avancar(16.0);
        p.soltar();
        p.avancar(80.0);
        assert_eq!(escala(&p), ESCALA_APERTADO, "96 ms: ainda afundado");
        p.avancar(64.0);
        let meio = escala(&p);
        assert!(meio > ESCALA_APERTADO && meio < 1.0, "voltando: {meio}");
        p.avancar(100.0);
        assert_eq!(p.atual(), None, "voltou ao normal");
    }

    #[test]
    fn toque_demorado_comeca_a_voltar_ao_soltar() {
        let mut p = Pressao::default();
        p.apertar(BOTAO);
        p.avancar(1_000.0);
        p.soltar();
        assert_eq!(escala(&p), ESCALA_APERTADO);
        p.avancar(60.0);
        assert!(escala(&p) > ESCALA_APERTADO);
        p.avancar(61.0);
        assert_eq!(p.atual(), None);
    }

    #[test]
    fn tempo_invalido_nao_estraga() {
        let mut p = Pressao::default();
        p.apertar(BOTAO);
        p.soltar();
        p.avancar(f32::NAN);
        p.avancar(-50.0);
        assert_eq!(escala(&p), ESCALA_APERTADO);
        p.avancar(f32::INFINITY);
        assert_eq!(p.atual(), None);
    }
}
