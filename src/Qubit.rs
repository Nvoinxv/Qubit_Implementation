// CARA PALING BAGUS
// KETIKA MENGIMPORT FILE
// YANG DI LUAR main.rs
// GUNAKAN LAH CREATE
use crate::Bilangan_Kompleks::{BilanganKompleks, Print_Bilangan_Kompleks};

#[derive(Copy, Debug, Clone)]
pub struct QubitStruct {
    // ALPHA REPRESENTASI KONDISI BIT 0
    // BETA REPRESENTASI KONDISI BIT 1
    // WALAUPUN KEDUANYA PERSAMAAN SEPERTI INI
    // ALPHA(1 0) + BETA(0 1)
    pub alpha: BilanganKompleks,
    pub beta: BilanganKompleks,
}

impl QubitStruct {
    pub fn perhitungan_qubit(mut self, parameter_qubit: QubitStruct) -> QubitStruct {
        // Di SINI AKAN MELAKUKAN IMPLEMENTASI
        // PADA PERHITUNGAN QUBIT
        // YANG MANA PERSAMAANNYA SEPERTI INI:
        // |A| + |B| = 1
        // KONDISINYA HARUS 1 TIDAK BOLEH NOL TERUTAMA PROBABILITASNYA

        let a_imag_2: f64 = (parameter_qubit.alpha.imag * parameter_qubit.alpha.imag);
        let a_real_2: f64 = (parameter_qubit.alpha.real * parameter_qubit.alpha.real);
        let alpha_numeric: f64 = a_imag_2 + a_real_2;

        let b_imag_2: f64 = (parameter_qubit.beta.imag * parameter_qubit.beta.imag);
        let b_real_2: f64 = (parameter_qubit.beta.real * parameter_qubit.beta.real);
        let beta_numeric: f64 = b_imag_2 + b_real_2;

        if alpha_numeric == 0.0 && beta_numeric == 0.0 {
            println!("PROBABILITAS TIDAK BOLEH NOL!");
        }

        let penggabungan_alpha_beta: f64 = alpha_numeric + beta_numeric;

        if penggabungan_alpha_beta == 0.0 {
            println!("TIDAK BISA DIBAGI DENGAN NOL!");
        }

        let normalisasi: f64 = 1.0 / penggabungan_alpha_beta.sqrt();

        self.alpha = BilanganKompleks {
            real: parameter_qubit.alpha.real * normalisasi,
            imag: parameter_qubit.alpha.imag * normalisasi,
        };

        self.beta = BilanganKompleks {
            real: parameter_qubit.beta.real * normalisasi,
            imag: parameter_qubit.beta.imag * normalisasi,
        };

        return self;
    }
}

pub fn print_qubit(parameter_qubit: QubitStruct) {
    Print_Bilangan_Kompleks(parameter_qubit.alpha);
    Print_Bilangan_Kompleks(parameter_qubit.beta);
}
