// DI SINI ADALAH
// BAGIAN UNTUK GERBANG
// LOGIKA PADA QUANTUM COMPUTING.
// INI IBARAT OR, NOT, AND, DLL VERSI KOMPUTER QUANTUM

use create::Bilangan_Kompleks::BilanganKompleks;
use create::Qubit::QubitStruct;

// INI AKAN BERGUNA
// ATAU DIPAKAI
// TERUTAMA GATE PI/8
const PI: f64 = 3.141592653589793238462;
const EULAR: f64 = 2.71828182845904523536;

struct MatrixGateQuantum {
    data_matrix: [[BilanganKompleks; 2]; 2], // GW FOKUS PADA 2 * 2
}

// DI SINI BERISI
// LOGIKA MATRIX UNTUK
// SETIAP GATE YANG AKAN DIIMPELEMNTASI!
impl MatrixGateQuantum {
    pub fn pauli_x() -> MatrixGateQuantum {
        MatrixGateQuantum {
            data_matrix: [
                [
                    BilanganKompleks {
                        real: 0.0,
                        imag: 0.0,
                    },
                    BilanganKompleks {
                        real: 1.0,
                        imag: 0.0,
                    },
                ],
                [
                    BilanganKompleks {
                        real: 1.0,
                        imag: 0.0,
                    },
                    BilanganKompleks {
                        real: 0.0,
                        imag: 0.0,
                    },
                ],
            ],
        }
    }

    pub fn pauli_y() -> MatrixGateQuantum {
        MatrixGateQuantum {
            data_matrix: [
                [
                    BilanganKompleks {
                        real: 0.0,
                        imag: 0.0,
                    },
                    BilanganKompleks {
                        real: 0.0,
                        imag: -1.0,
                    },
                ],
                [
                    BilanganKompleks {
                        real: 0.0,
                        imag: 1.0,
                    },
                    BilanganKompleks {
                        real: 0.0,
                        imag: 0.0,
                    },
                ],
            ],
        }
    }

    pub fn pauli_z(self) -> MatrixGateQuantum {
        MatrixGateQuantum {
            data_matrix: [
                [
                    BilanganKompleks {
                        real: 1.0,
                        imag: 0.0,
                    },
                    BilanganKompleks {
                        real: 0.0,
                        imag: 0.0,
                    },
                ],
                [
                    BilanganKompleks {
                        real: 0.0,
                        imag: 0.0,
                    },
                    BilanganKompleks {
                        real: -1.0,
                        imag: 0.0,
                    },
                ],
            ],
        }
    }

    pub fn hadarmad(self) -> MatrixGateQuantum {
        let kondisi_superposisi: f64 = 1.0 / (2.0).sqrt();

        MatrixGateQuantum {
            data_matrix: [
                [
                    BilanganKompleks {
                        real: kondisi_superposisi,
                        imag: 0.0,
                    },
                    BilanganKompleks {
                        real: kondisi_superposisi,
                        imag: 0.0,
                    },
                ],
                [
                    BilanganKompleks {
                        real: kondisi_superposisi,
                        imag: kondisi_superposisi,
                    },
                    BilanganKompleks {
                        real: -kondisi_superposisi,
                        imag: kondisi_superposisi,
                    },
                ],
            ],
        }
    }

    pub fn phase(self) -> MatrixGateQuantum {
        MatrixGateQuantum {
            data_matrix: [
                [
                    BilanganKompleks {
                        real: 1.0,
                        imag: 0.0,
                    },
                    BilanganKompleks {
                        real: 0.0,
                        imag: 0.0,
                    },
                ],
                [
                    BilanganKompleks {
                        real: 0.0,
                        imag: 0.0,
                    },
                    BilanganKompleks {
                        real: 0.0,
                        imag: 1.0,
                    },
                ],
            ],
        }
    }

    pub fn pi_8_gate(self) -> MatrixGateQuantum {
        let persamaan_pangkat: f64 = PI / 4.0;

        let eular_real: f64 = persamaan_pangkat.cos();
        let eular_imag: f64 = persamaan_pangkat.sin();

        MatrixGateQuantum {
            data_matrix: [
                [
                    BilanganKompleks {
                        real: 1.0,
                        imag: 0.0,
                    },
                    BilanganKompleks {
                        real: 0.0,
                        imag: 0.0,
                    },
                ],
                [
                    BilanganKompleks {
                        real: 0.0,
                        imag: 0.0,
                    },
                    BilanganKompleks {
                        real: eular_real,
                        imag: eular_imag,
                    },
                ],
            ],
        }
    }

    pub fn perhitungan_gate(self, qubit: QubitStruct) -> QubitStruct {
        let alpha_awal = qubit.alpha;
        let beta_awal = qubit.beta;

        let alpha_matrix: BilanganKompleks =
            (self.data_matrix[0][0] * alpha_awal + self.data_matrix[0][1] * beta_awal);

        let beta_matrix: BilanganKompleks =
            (self.data_matrix[1][0] * alpha_awal + self.data_matrix[1][1] * beta_awal);

        return QubitStruct {
            alpha: alpha_matrix,
            beta: beta_matrix,
        };
    }
}
