pub fn diviser(numérateur: f64, dénominateur: f64) -> Result<f64, String>{
    if dénominateur == 0.0{
        Err(String::from("division by 0 is not possbible"))
    }
    else{
        Ok(numérateur / dénominateur)
    }
}