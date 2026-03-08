use anchor_lang::prelude::*;

declare_id!("RShByKDTJuP6Dgm8WKHuVuNu9zfRyB4Pmg4xtV9P1JW");

#[program]
pub mod coleccion_tenis {
    use super::*;

    //Aquí creo la colección
    pub fn crear_coleccion(context: Context<NuevaColeccion>, nombre: String) -> Result<()> {
        let owner_id = context.accounts.owner.key();
        let tenis: Vec<Tenis> = Vec::new();

        context.accounts.coleccion.set_inner(Coleccion {
            owner: owner_id,
            nombre,
            tenis,
        });

        Ok(())
    }

    //Aquí es para que agregar los tenis
    pub fn agregar_tenis(
        context: Context<NuevoTenis>,
        nombre: String,
        marca: String,
        precio: u16,
    ) -> Result<()> {
        require!(
            context.accounts.coleccion.owner == context.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let tenis = Tenis {
            nombre,
            marca,
            precio,
            disponible: true,
        };

        context.accounts.coleccion.tenis.push(tenis);
        Ok(())
    }

    //Este otro es para la eliminacion
    pub fn eliminar_tenis(context: Context<NuevoTenis>, nombre: String) -> Result<()> {
        require!(
            context.accounts.coleccion.owner == context.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let tenis = &mut context.accounts.coleccion.tenis;

        for i in 0..tenis.len() {
            if tenis[i].nombre == nombre {
                tenis.remove(i);
                msg!("Tenis {} eliminados!", nombre);
                return Ok(());
            }
        }

        //Este error aparece cuando el tenis no existe
        Err(Errores::TenisNoExiste.into())
    }

    //Esto es para poder ver los tenis que se han creado
    pub fn ver_tenis(context: Context<NuevoTenis>) -> Result<()> {
        msg!("Lista de tenis: {:#?}", context.accounts.coleccion.tenis);
        Ok(())
    }

    //Aquí puse la función para cambiar si los tenis estan disponibles o no
    pub fn alternar_disponibilidad(context: Context<NuevoTenis>, nombre: String) -> Result<()> {
        require!(
            context.accounts.coleccion.owner == context.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let tenis = &mut context.accounts.coleccion.tenis;

        for i in 0..tenis.len() {
            if tenis[i].nombre == nombre {
                let estado = tenis[i].disponible;
                tenis[i].disponible = !estado;

                msg!(
                    "Disponibilidad de {} ahora es {}",
                    nombre,
                    tenis[i].disponible
                );

                return Ok(());
            }
        }

        Err(Errores::TenisNoExiste.into())
    }

    //Cambiar el precio de algún tenis
    pub fn cambiar_precio(
        context: Context<NuevoTenis>,
        nombre: String,
        nuevo_precio: u16,
    ) -> Result<()> {
        require!(
            context.accounts.coleccion.owner == context.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let tenis = &mut context.accounts.coleccion.tenis;

        for i in 0..tenis.len() {
            if tenis[i].nombre == nombre {
                tenis[i].precio = nuevo_precio;

                msg!("Nuevo precio de {}: {}", nombre, nuevo_precio);

                return Ok(());
            }
        }

        Err(Errores::TenisNoExiste.into())
    }

    //Esta función es para hacer la compra de los tenis
    pub fn comprar_tenis(context: Context<NuevoTenis>, nombre: String) -> Result<()> {
        let tenis = &mut context.accounts.coleccion.tenis;

        for i in 0..tenis.len() {
            if tenis[i].nombre == nombre {
                if tenis[i].disponible == false {
                    msg!("Los tenis ya fueron comprados");
                    return Ok(());
                }

                tenis[i].disponible = false;
                msg!("Los tenis {} fueron comprados", nombre);

                return Ok(());
            }
        }

        Err(Errores::TenisNoExiste.into())
    }

    //Esta función es la encargada de contar los tenis disponibles
    pub fn contar_disponibles(context: Context<NuevoTenis>) -> Result<()> {
        let tenis = &context.accounts.coleccion.tenis;

        let mut contador = 0;

        for i in 0..tenis.len() {
            if tenis[i].disponible {
                contador += 1;
            }
        }

        msg!("Tenis disponibles actualmente: {}", contador);

        Ok(())
    }
}

#[error_code]
pub enum Errores {
    #[msg("No eres el propietario de la coleccion")]
    NoEresElOwner,

    #[msg("El tenis no existe")]
    TenisNoExiste,
}

#[account]
#[derive(InitSpace)]

pub struct Coleccion {
    owner: Pubkey,

    #[max_len(60)]
    pub nombre: String,
    #[max_len(10)]
    pub tenis: Vec<Tenis>,
}

#[derive(
    AnchorSerialize, 
    AnchorDeserialize,
    Clone,
    InitSpace,
    PartialEq,
    Debug
    )]

pub struct Tenis {
    #[max_len(60)]
    pub nombre: String,
    #[max_len(40)]
    pub marca: String,
    pub precio: u16,
    pub disponible: bool,
}

#[derive(Accounts)]
pub struct NuevaColeccion<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = Coleccion::INIT_SPACE + 8,
        seeds = [b"coleccion", owner.key().as_ref()],
        bump
    )]
    pub coleccion: Account<'info,Coleccion>,
    pub system_program: Program<'info,System>,
}

#[derive(Accounts)]
pub struct NuevoTenis<'info> {
    pub owner: Signer<'info>,

    #[account(mut)]
    pub coleccion: Account<'info,Coleccion>,
}
