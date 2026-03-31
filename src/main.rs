mod errors;
mod enums;
mod structure;

use colored::*;
use enums::Commande;
use errors::diviser;
use structure::Utilisateur;
use structure::lire_le_texte;
use structure::be_anonymous;

fn main() {

    //string, borrowing and clone
    let mut s1 = Utilisateur { pseudo: String::from("alexis"), age: 19, actif: true};
    lire_le_texte(&s1.pseudo);
    be_anonymous(&mut s1);
    lire_le_texte(&s1.pseudo); // On prête s1
    println!("s1 est toujours là : {:?}", s1);

    // exception management 
    let resultat = diviser(30.0,0.0);
    match resultat{
        Err(message) => println!("{}",message),
        Ok(valeur) => println!("le resultat est : {}",valeur),
        
        
    }

    //enum
    let ma_commande = Commande::Addition(110);

    match ma_commande{
        Commande::Pizza(nom) => println!("commande {} en cours !",nom),
        Commande::Salade => println!("commande de salade en cours"),
        Commande::Addition(val) if val > 100 => println!("DAMMMMN"),
        Commande::Addition(val) => println!("cela coutera : {}",val),
    }

    // vectors and for
    let prix = vec![10,30,55,110];
    for p in &prix{
        if *p > 50 {
            println!("{} est un prix Cher !",p);
        }
        else{
            println!("{} est un prix Abordable !",p);
        }
    }

    // dependancies practicing
    println!("{}","this will be green and bold !".green().bold());
}
