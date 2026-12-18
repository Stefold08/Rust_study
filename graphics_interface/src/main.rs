use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Law of Cosines Calculator",
        options,
        Box::new(|_cc| Ok(Box::new(MyApp::default()))),
    )
}

// Struttura che memorizza lo stato della finestra (input e risultato)
struct MyApp {
    a: String,
    b: String,
    angle: String,
    result: String,
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            a: "5.0".to_owned(),
            b: "7.0".to_owned(),
            angle: "60.0".to_owned(),
            result: String::new(),
        }
    }
}

// La tua funzione matematica (adattata per restituire il valore alla GUI)
fn law_of_cosines(a: f64, b: f64, angle_degrees: f64) -> f64 {
    (a.powi(2) + b.powi(2) - 2.0 * a * b * angle_degrees.to_radians().cos()).sqrt()
}

// Disegno dell'interfaccia
// Disegno dell'interfaccia (aggiornato per eframe 0.38)
impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Teorema del Coseno");

            ui.horizontal(|ui| {
                ui.label("Lato a: ");
                ui.text_edit_singleline(&mut self.a);
            });

            ui.horizontal(|ui| {
                ui.label("Lato b: ");
                ui.text_edit_singleline(&mut self.b);
            });

            ui.horizontal(|ui| {
                ui.label("Angolo (gradi): ");
                ui.text_edit_singleline(&mut self.angle);
            });

            if ui.button("Calcola").clicked() {
                if let (Ok(a), Ok(b), Ok(ang)) = (
                    self.a.parse::<f64>(),
                    self.b.parse::<f64>(),
                    self.angle.parse::<f64>(),
                ) {
                    let c = law_of_cosines(a, b, ang);
                    self.result = format!("Lato c = {:.2}", c);
                } else {
                    self.result = "Inserisci numeri validi!".to_owned();
                }
            }

            ui.label(&self.result);
        });
    }
}
