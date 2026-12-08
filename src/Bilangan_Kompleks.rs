use std::ops::Add;
use std::ops::Div;
use std::ops::Mul;
use std::ops::Sub;

#[allow(non_snake_case)]
#[derive(Debug, Clone, PartialEq, Copy)]
pub struct BilanganKompleks {
    pub real: f64,
    pub imag: f64,
}

// KITA AKAN MEMBUAT SESUATU
// OPERATOR MODIFIKASI AGAR
// BISA MENYESUAIKAN DENGAN
// BILANGAN KOMPLEKS
#[allow(non_snake_case)]
impl Add for BilanganKompleks {
    type Output = Self;

    fn add(self, x: BilanganKompleks) -> Self {
        Self {
            real: self.real + x.real,
            imag: self.imag + x.imag,
        }
    }
}

#[allow(non_snake_case)]
impl Sub for BilanganKompleks {
    type Output = Self;

    fn sub(self, x: BilanganKompleks) -> Self {
        Self {
            real: self.real - x.real,
            imag: self.imag - x.imag,
        }
    }
}

#[allow(non_snake_case)]
impl Div for BilanganKompleks {
    type Output = Self;

    fn div(self, x: BilanganKompleks) -> Self {
        // PENYEBUT INI DI PANGKATKAN C DAN D
        // DENGAN 2
        let penyebut = (self.imag * self.imag) + (x.real * x.real);

        if penyebut == 0.0 {
            println!("TIDAK BISA DIBAGI DENGAN NOL!");
        }

        Self {
            real: (x.real * self.real) + (x.imag * self.imag) / penyebut,
            imag: (x.imag * self.real) + (x.real * self.imag) / penyebut,
        }
    }
}

#[allow(non_snake_case)]
impl Mul for BilanganKompleks {
    type Output = Self;

    fn mul(self, x: BilanganKompleks) -> Self {
        Self {
            real: (x.real * self.real - x.imag * self.imag),
            imag: (x.real * self.imag + x.imag * self.real),
        }
    }
}

// INI BUAT MENAMPILKAN
// OUTPUT DARI BILANGAN KOMPLEKS
// AGAR HASILNYA BISA DIBEDAKAN!
#[allow(non_snake_case)]
pub fn Print_Bilangan_Kompleks(x: BilanganKompleks) {
    println!("{} + {}i", x.real, x.imag);
}
