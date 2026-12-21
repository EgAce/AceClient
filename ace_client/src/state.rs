impl Default for State {
    fn default() -> Self {
        let mut s = Self {
            on: [false; MODULES.len()],
            gui_open: false, sel: 0, cat: 0, tick: 0, swing_release: false,
            aura_cd: 0, clicker_cd: 0, xray: false, carving: false, cursor: 0,
            found: Vec::new(), trail: Vec::new(), seen: Vec::new(),
            ghosts: Vec::new(), chunks: Vec::new(), cam: None, spin: 0.0,
        };
        for i in [
            crate::modules::XRAY_I, crate::modules::ESP_I, crate::modules::TRACERS_I,
            crate::modules::NAMETAGS_I, crate::modules::FULLBRIGHT_I,
        ] {
            s.on[i] = true;
        }
        s
    }
}
