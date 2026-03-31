#[derive(Debug)]
pub struct Utilisateur {
    pub pseudo: String,
    pub age: u32,
    pub actif: bool,
}


pub fn lire_le_texte(texte: &String) { // On ajoute le & ici !
    println!("Tu te nommes : {}", texte);
} 

pub fn be_anonymous(name: &mut Utilisateur){
    name.pseudo = String::from("anonymous");
}
