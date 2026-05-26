use clap::Parser;

#[derive(Parser)]
#[command(author,version,about)]
struct Args{
    #[arg(short,long,long_about = "底数为2的指数运算")]
    exponent: f64
}


fn two_square(num:f64) -> ()
{
    let res = 2_f64.powf(num);
    println!("2 ^ {} = {}",num,res);
}


fn main()
{
    let arg = Args::parse();
    two_square(arg.exponent);
}

#[cfg(test)]
mod tests{
    use super::*;

    #[test]
    fn it_works()
    {
        two_square(2_f64);    
    }
}