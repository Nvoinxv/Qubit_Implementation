// BAGIAN IMPLEMENTASI PENGUKURAN
// PADA QUBIT.

use crate::Bilangan_Kompleks::BilanganKompleks;
use crate::Gate_Qubit::MatrixGateQuantum;
use crate::Qubit::QubitStruct;

use rand::Rng;

pub struct MeasureQuantum {
    pub random_float_qubit: f64,
    pub hasil_perhitungan: i64,
}

impl MeasureQuantum {
    pub fn perhitungan_measure_qubit(mut self, qubit: QubitStruct) -> QubitStruct {
        // BAGIAN INI MENGUBAH SUATU PERHITUNGAN
        // QUBIT YANG BANYAK FLOAT MENJADI
        // SUATU PROBABILITAS 0 HINGGA 1
        // KARENA KOMPUTER HANYA PAHAM ITU.
        let alpha_baru = qubit.alpha;
        let beta_baru = qubit.beta;

        let alpha_numeric: f64 =
            (alpha_baru.real * alpha_baru.real) + (alpha_baru.imag * alpha_baru.imag);

        let beta_numeric: f64 =
            (beta_baru.real * beta_baru.real) + (beta_baru.imag * beta_baru.imag);

        let penggabungan_probabilitas: f64 = alpha_numeric + beta_numeric;

        if penggabungan_probabilitas <= 0.0 {
            println!("PROBABILITAS TIDAK BOLEH NOL!")
        }

        let probabilitas_alpha: f64 = alpha_numeric / penggabungan_probabilitas;
        let mut rand_ = rand::rng();

        self.random_float_qubit = rand_.random_range(0.0..=1.0);

        if self.random_float_qubit < probabilitas_alpha {
            self.hasil_perhitungan = 0;
        } else if self.random_float_qubit >= probabilitas_alpha {
            self.hasil_perhitungan = 1;
        }

        match self.hasil_perhitungan {
            0 => {
                println!("HASIL BIT ADALAH 0");

                return QubitStruct {
                    alpha: BilanganKompleks {
                        real: 1.0,
                        imag: 0.0,
                    },

                    beta: BilanganKompleks {
                        real: 0.0,
                        imag: 1.0,
                    },
                };
            }

            1 => {
                println!("HASIL BIT ADALAH 1");

                return QubitStruct {
                    alpha: BilanganKompleks {
                        real: 0.0,
                        imag: 1.0,
                    },

                    beta: BilanganKompleks {
                        real: 1.0,
                        imag: 0.0,
                    },
                };
            }

            _ => {
                panic!("HASIL PENGUKURAN TIDAK VALID!");
            }
        }
    }
}
