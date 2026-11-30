//! UniCraft WebAssembly Browser Entry Point.

#[cfg(target_arch = "wasm32")]
use eframe::WebRunner;
#[cfg(target_arch = "wasm32")]
use unicraft::{UniCraftApp, install_unified_icons};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
use web_sys::HtmlCanvasElement;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub struct WebHandle {
    runner: WebRunner,
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
impl WebHandle {
    #[wasm_bindgen(constructor)]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            runner: WebRunner::new(),
        }
    }

    #[wasm_bindgen]
    pub async fn start(&self, canvas_id: &str) -> Result<(), JsValue> {
        install_unified_icons();

        let canvas = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id(canvas_id))
            .and_then(|e| e.dyn_into::<HtmlCanvasElement>().ok())
            .ok_or_else(|| JsValue::from_str(&format!("Canvas with id '{canvas_id}' not found")))?;

        let web_options = eframe::WebOptions::default();

        self.runner
            .start(
                canvas,
                web_options,
                Box::new(|cc| Ok(Box::new(UniCraftApp::new(cc)))),
            )
            .await
    }
}

fn main() {
    #[cfg(target_arch = "wasm32")]
    {
        std::panic::set_hook(Box::new(console_error_panic_hook::hook));
        log::info!("Starting UniCraft WebAssembly Engine...");

        let runner = WebRunner::new();
        wasm_bindgen_futures::spawn_local(async move {
            install_unified_icons();

            let canvas_opt = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.get_element_by_id("unicraft_canvas"))
                .and_then(|e| e.dyn_into::<HtmlCanvasElement>().ok());

            if let Some(canvas) = canvas_opt {
                let web_options = eframe::WebOptions::default();
                let start_result = runner
                    .start(
                        canvas,
                        web_options,
                        Box::new(|cc| Ok(Box::new(UniCraftApp::new(cc)))),
                    )
                    .await;

                if let Err(e) = start_result {
                    log::error!("Failed to start UniCraft WebAssembly runner: {e:?}");
                } else if let Some(document) = web_sys::window().and_then(|w| w.document())
                    && let Some(loading) = document.get_element_by_id("loading")
                {
                    let _ = loading.set_attribute("style", "opacity: 0; pointer-events: none;");
                }
            } else {
                log::error!("Failed to locate #unicraft_canvas in DOM");
            }
        });
    }
}
