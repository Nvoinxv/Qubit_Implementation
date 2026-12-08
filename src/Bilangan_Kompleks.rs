use ops::Add 
use ops::Sub
use ops::Div
use ops::Mul

##[derive(Debug, Clone)]
pub struct BilanganKompleks {
    pub real : f64,
    pub imag : f64,
}

// KITA AKAN MEMBUAT SESUATU 
// OPERATOR MODIFIKASI AGAR 
// BISA MENYESUAIKAN DENGAN 
// BILANGAN KOMPLEKS 
impl Add for BilanganKompleks {
    type Output = Self;

    pub fn add(&mut self, x : BilanganKompleks) -> Self {
        Self {
            real : self.real + x.real,
            imag : self.imag + x.imag,
        }
    } 
}

impl Sub for BilanganKompleks {
    type Output = Self;

    pub fn sub(&mut self, x : BilanganKompleks) -> Self {
        Self {
            real : self.real - x.real,
            imag : self.imag - x.imag,
        }
    }
}

impl Div for BilanganKompleks {
    type Output = Self;

    pub fn div(&mut self, x : BilanganKompleks) -> Self {
        // PENYEBUT INI DI PANGKATKAN C DAN D
        // DENGAN 2
        let penyebut = (self.imag * self.imag) + (x.real * x.real);

        if penyebut == 0.0 {
            println!("TIDAK BISA DIBAGI DENGAN NOL!");
        }

        Self {
            real : (x.real * self.real) + (x.imag * self.imag) / penyebut,
            imag : (x.imag * self.real) + (x.real * self.imag) / penyebut;
        }
    }
}

impl Mul for BilanganKompleks {
    type Output = Self;

    pub fn mul(&mut self, x : BilanganKompleks) -> Self {
        Self {
            real : (x.real * self.real - x.imag * self.imag),
            imag : (x.real * self.imag + x.imag * self.real),
        }
    }
}

// INI BUAT MENAMPILKAN 
// OUTPUT DARI BILANGAN KOMPLEKS 
// AGAR HASILNYA BISA DIBEDAKAN!
pub fn Print_Bilangan_Kompleks(&mut self, x : BilanganKompleks) {
    println!("{} + {}i", x.real, x.imag);
}
